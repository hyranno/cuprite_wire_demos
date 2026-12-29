/* The handles that the files of STM32CubeMX define, and `printf`. */
#include "main.h"
#include "tim.h"
#include "adc.h"
#include "i2c.h"
#include "spi.h"
#include "iwdg.h"
#include "com.h"
#include <stdarg.h>
#include <ucontext.h>

struct host host;
GPIO_TypeDef host_gpio[4] = {{'A'}, {'B'}, {'C'}, {'D'}};
/* The prescalers and the reload values of `tim.c`. */
TIM_HandleTypeDef htim1 = {1, 0, 999, {7199}}, htim2 = {2, 0, 999, {7199}};
TIM_HandleTypeDef htim3 = {3, 0, 9999, {71}}, htim4 = {4, 0, 999, {7199}};
ADC_HandleTypeDef hadc1;
I2C_HandleTypeDef hi2c1, hi2c2;
SPI_HandleTypeDef hspi1, hspi2;
IWDG_HandleTypeDef hiwdg;

void MX_GPIO_Init(void) {}
void MX_DMA_Init(void) {}
void MX_ADC1_Init(void) {}
void MX_I2C1_Init(void) {}
void MX_I2C2_Init(void) {}
void MX_SPI1_Init(void) {}
void MX_SPI2_Init(void) {}
void MX_TIM1_Init(void) {}
void MX_TIM2_Init(void) {}
void MX_TIM3_Init(void) {}
void MX_TIM4_Init(void) {}
void MX_USB_DEVICE_Init(void) {}
void MX_IWDG_Init(void) {}

uint8_t CDC_Transmit_FS(uint8_t *data, uint16_t size) {
    host.usb_send(host.context, data, size);
    return 0;
}

int host_printf(const char *format, ...) {
    char text[256];
    va_list arguments;
    va_start(arguments, format);
    int length = vsnprintf(text, sizeof text, format, arguments);
    va_end(arguments);
    for (const char *c = text; *c; c++) __io_putchar(*c);
    return length;
}

/* `main` never returns, so it has a stack of its own, and `host_run` switches to it. It switches back where `main` waits for
 * the time: in `HAL_Delay`, and when it has read the same time twice. The interrupts run in between, on the other stack. */
int firmware_main(void);
static ucontext_t outside, inside;
static _Alignas(16) char stack[256 * 1024];
static int in_main;

static void enter(void) { firmware_main(); }

void host_run(void) {
    if (!inside.uc_stack.ss_sp) {
        getcontext(&inside);
        inside.uc_stack.ss_sp = stack;
        inside.uc_stack.ss_size = sizeof stack;
        makecontext(&inside, enter, 0);
    }
    in_main = 1;
    swapcontext(&outside, &inside);
    in_main = 0;
}

uint32_t HAL_GetTick(void) {
    static uint32_t last, reads;
    uint32_t now = host.tick(host.context);
    if (!in_main) return now;
    if (now == last && reads == 2) {
        swapcontext(&inside, &outside);
        now = host.tick(host.context);
    }
    reads = now == last ? reads + 1 : 1;
    last = now;
    return now;
}

void HAL_Delay(uint32_t milliseconds) {
    if (!in_main) abort(); /* The time stands still in an interrupt. */
    uint32_t start = host.tick(host.context);
    while (host.tick(host.context) - start < milliseconds) swapcontext(&inside, &outside);
}

/* What a test wants to see of `hfsm`, so that nothing outside has to know its layout. */
void host_control(int32_t out[5]) {
    int32_t values[5] = {hfsm.state, hfsm.tc_temperature, hfsm.rtd_temperature, hfsm.temperature,
                         hfsm.target_temperature};
    memcpy(out, values, sizeof values);
}
