/* What the firmware asks of the circuit. ../src/lib.rs is the other end. */
#include <stddef.h>
#include <stdint.h>

enum soc_call { SOC_IDLE, SOC_GPIO, SOC_PWM, SOC_ADC, SOC_I2C_WRITE, SOC_I2C_READ, SOC_ADV_START, SOC_ADV_STOP };

struct soc_request {
    uint64_t time_us;
    uint32_t call, a, b, size;
    uint8_t data[40];
};

struct soc_reply {
    int32_t value;
    uint8_t data[12];
};

/* Asks, and waits for the answer. The time of the firmware stands still. */
struct soc_reply soc_ask(enum soc_call call, uint32_t a, uint32_t b, const void *data, size_t size);
