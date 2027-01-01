/*
 * The peripherals of the microcontroller that the firmware uses, as drivers of Zephyr: each call is a request to the
 * simulation of the circuit, with its time. There is none at a fixed period, so a long sleep is one step.
 */
#include <string.h>
#include <zephyr/drivers/adc.h>
#include <zephyr/drivers/gpio.h>
#include <zephyr/drivers/i2c.h>
#include <zephyr/drivers/pwm.h>
#include <zephyr/kernel.h>

#include "link_host.h"
#include "soc.h"

BUILD_ASSERT(sizeof(struct soc_request) == 64 && sizeof(struct soc_reply) == 16);

static bool linked;

struct soc_reply soc_ask(enum soc_call call, uint32_t a, uint32_t b, const void *data, size_t size)
{
    struct soc_request request = { k_ticks_to_us_floor64(k_uptime_ticks()), call, a, b, size };
    struct soc_reply reply;
    uint8_t seen, waiting = 0;

    __ASSERT_NO_MSG(size <= sizeof(request.data));
    if (size > 0) {
        memcpy(request.data, data, size);
    }
    if (!linked) {
        link_open();
        linked = true;
    }
    /* `FirmwareProcess::exchange` answers at once, but the answer is known only at the time of the request. So: twice. */
    link_exchange(&request, sizeof(request), &seen, 1);
    link_exchange(&waiting, 1, &reply, sizeof(reply));
    return reply;
}

void sys_trace_idle_user(void)
{
    soc_ask(SOC_IDLE, 0, 0, NULL, 0);
}

/* GPIO */

struct port_data {
    struct gpio_driver_data common;
    gpio_port_value_t out;
};

struct port_config {
    struct gpio_driver_config common;
    uint32_t number;
};

static int port_write(const struct device *dev, gpio_port_value_t out)
{
    const struct port_config *config = dev->config;
    struct port_data *data = dev->data;
    gpio_port_pins_t changed = out ^ data->out;

    data->out = out;
    for (; changed != 0; changed &= changed - 1) {
        uint32_t pin = find_lsb_set(changed) - 1;

        soc_ask(SOC_GPIO, 32 * config->number + pin, (out >> pin) & 1, NULL, 0);
    }
    return 0;
}

static int port_configure(const struct device *dev, gpio_pin_t pin, gpio_flags_t flags)
{
    struct port_data *data = dev->data;

    if (flags & GPIO_OUTPUT_INIT_HIGH) {
        return port_write(dev, data->out | BIT(pin));
    }
    return flags & GPIO_OUTPUT_INIT_LOW ? port_write(dev, data->out & ~BIT(pin)) : 0;
}

/* The only input is the button, which is not pressed. */
static int port_get(const struct device *dev, gpio_port_value_t *value)
{
    *value = UINT32_MAX;
    return 0;
}

static int port_set_masked(const struct device *dev, gpio_port_pins_t mask, gpio_port_value_t value)
{
    return port_write(dev, (((struct port_data *)dev->data)->out & ~mask) | (value & mask));
}

static int port_set(const struct device *dev, gpio_port_pins_t pins)
{
    return port_set_masked(dev, pins, pins);
}

static int port_clear(const struct device *dev, gpio_port_pins_t pins)
{
    return port_set_masked(dev, pins, 0);
}

static int port_toggle(const struct device *dev, gpio_port_pins_t pins)
{
    return port_write(dev, ((struct port_data *)dev->data)->out ^ pins);
}

static DEVICE_API(gpio, port_api) = {
    .pin_configure = port_configure,
    .port_get_raw = port_get,
    .port_set_masked_raw = port_set_masked,
    .port_set_bits_raw = port_set,
    .port_clear_bits_raw = port_clear,
    .port_toggle_bits = port_toggle,
};

#define PORT(node, n)                                                                                                  \
    static struct port_data port_data_##n;                                                                             \
    static const struct port_config port_config_##n = { { .port_pin_mask = UINT32_MAX }, n };                          \
    DEVICE_DT_DEFINE(node, NULL, NULL, &port_data_##n, &port_config_##n, PRE_KERNEL_1, 40, &port_api);
PORT(DT_NODELABEL(gpio0), 0)
PORT(DT_NODELABEL(gpio1), 1)

/* PWM, with the clock of 16 MHz */

static int pwm_set_cycles_(const struct device *dev, uint32_t channel, uint32_t period, uint32_t pulse, pwm_flags_t flags)
{
    __ASSERT_NO_MSG(channel == 0 && (flags & PWM_POLARITY_MASK) == PWM_POLARITY_NORMAL);
    soc_ask(SOC_PWM, period, pulse, NULL, 0);
    return 0;
}

static int pwm_cycles_per_sec(const struct device *dev, uint32_t channel, uint64_t *cycles)
{
    *cycles = 16000000;
    return 0;
}

static DEVICE_API(pwm, pwm_api) = { .set_cycles = pwm_set_cycles_, .get_cycles_per_sec = pwm_cycles_per_sec };
DEVICE_DT_DEFINE(DT_NODELABEL(pwm0), NULL, NULL, NULL, NULL, PRE_KERNEL_1, 40, &pwm_api);

/* ADC */

static struct adc_channel_cfg channels[8];

static int adc_setup(const struct device *dev, const struct adc_channel_cfg *channel)
{
    channels[channel->channel_id] = *channel;
    return 0;
}

static int adc_read_(const struct device *dev, const struct adc_sequence *sequence)
{
    const struct adc_channel_cfg *channel = &channels[find_lsb_set(sequence->channels) - 1];
    const uint8_t setup[3] = { channel->gain, channel->reference, sequence->resolution };

    *(int16_t *)sequence->buffer = soc_ask(SOC_ADC, channel->input_positive, 0, setup, sizeof(setup)).value;
    return 0;
}

static DEVICE_API(adc, adc_api) = { .channel_setup = adc_setup, .read = adc_read_, .ref_internal = 600 };
DEVICE_DT_DEFINE(DT_NODELABEL(adc), NULL, NULL, NULL, NULL, POST_KERNEL, 40, &adc_api);

/* I2C: 9 bits for each byte and for the address */

static int i2c_configure_(const struct device *dev, uint32_t config)
{
    return 0;
}

static int i2c_transfer_(const struct device *dev, struct i2c_msg *messages, uint8_t count, uint16_t address)
{
    for (int i = 0; i < count; i++) {
        struct i2c_msg *m = &messages[i];
        bool read = m->flags & I2C_MSG_READ;
        struct soc_reply reply;

        k_sleep(K_USEC((m->len + 1) * 9 * 10));
        reply = soc_ask(read ? SOC_I2C_READ : SOC_I2C_WRITE, address, m->len, read ? NULL : m->buf, read ? 0 : m->len);
        if (reply.value != 0) {
            return reply.value;
        }
        if (read) {
            __ASSERT_NO_MSG(m->len <= sizeof(reply.data));
            memcpy(m->buf, reply.data, m->len);
        }
    }
    return 0;
}

static DEVICE_API(i2c, i2c_api) = { .configure = i2c_configure_, .transfer = i2c_transfer_ };
DEVICE_DT_DEFINE(DT_NODELABEL(i2c0), NULL, NULL, NULL, NULL, POST_KERNEL, 50, &i2c_api);
