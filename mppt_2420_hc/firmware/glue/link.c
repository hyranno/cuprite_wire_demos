/*
 * Connects the emulated drivers of the firmware with the circuit. Each millisecond it writes what the firmware does to the
 * file descriptor 101, and waits for the values of the ADC from 100. While it waits, the time of the firmware stands still.
 * ../src/lib.rs is the other end.
 */
#include <libresolar/drivers/daq.h>
#include <libresolar/drivers/daq_emul.h>
#include <libresolar/drivers/half_bridge.h>
#include <libresolar/drivers/power_switch.h>
#include <nsi_host_trampolines.h>
#include <posix_board_if.h>
#include <zephyr/init.h>
#include <zephyr/kernel.h>

#include "setup.h"

#define DAQ_NODE DT_INST(0, libresolar_daq_emul)
#define CH(name) DAQ_CHANNEL(DAQ_NODE, name)

static const struct device *const daq = DEVICE_DT_GET(DAQ_NODE);
static const struct device *const bridge = DEVICE_DT_GET(DT_NODELABEL(halfbridge));
static const struct device *const load_switch = DEVICE_DT_GET(DT_NODELABEL(load_switch));

static void exchange(struct k_timer *timer)
{
    const struct {
        uint32_t time;
        float duty;
        uint32_t converter_on, load_on;
        /* Only for the tests to look at. */
        uint32_t charger, control, errors, load_errors;
    } out = {
        k_uptime_get(),
        half_bridge_get_duty_cycle(bridge),
        half_bridge_is_enabled(bridge),
        power_switch_is_on(load_switch),
        charger.state,
        dcdc.state,
        dev_stat.error_flags,
        load.error_flags,
    };
    static const int channels[4] = { CH(v_high), CH(v_low), CH(i_dcdc), CH(i_load) };
    uint16_t codes[4];

    nsi_host_write(101, &out, sizeof(out));
    if (nsi_host_read(100, codes, sizeof(codes)) != sizeof(codes)) {
        posix_exit(0); /* The simulation has ended. */
    }
    for (int i = 0; i < 4; i++) {
        /* 12 bits with the reference of the board, 2.048 V, as the left-aligned value for that of the emulated driver. */
        daq_emul_set_raw(daq, channels[i], codes[i] * 16 * 2048 / DAQ_EMUL_VREF_MV);
    }
    daq_emul_process_all(daq);
}

K_TIMER_DEFINE(link_timer, exchange, NULL);

static int link_init(void)
{
    /* 25 °C at the MOSFETs and 30 °C in the microcontroller, always. */
    daq_emul_set_raw(daq, CH(temp_fets), 32768);
    daq_emul_set_raw(daq, CH(temp_mcu), 4096 * 760 / 3300 * 16);
    k_timer_start(&link_timer, K_MSEC(1), K_MSEC(1));
    return 0;
}

SYS_INIT(link_init, APPLICATION, 99);
