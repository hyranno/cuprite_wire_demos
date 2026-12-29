/* A stand-in for the HAL of ST: only what the firmware uses, with the names of the HAL and nothing of its code. What
 * reaches the hardware calls the table `host`, which the program that loads the firmware fills in. */
#pragma once
#include <stdint.h>

typedef enum { HAL_OK, HAL_ERROR } HAL_StatusTypeDef;
#define HAL_MAX_DELAY 0xFFFFFFFFU

typedef struct { char name; } GPIO_TypeDef;
typedef enum { GPIO_PIN_RESET, GPIO_PIN_SET } GPIO_PinState;
extern GPIO_TypeDef host_gpio[4];
#define GPIOA (&host_gpio[0])
#define GPIOB (&host_gpio[1])
#define GPIOC (&host_gpio[2])
#define GPIOD (&host_gpio[3])
#define GPIO_PIN_0 0x0001
#define GPIO_PIN_1 0x0002
#define GPIO_PIN_2 0x0004
#define GPIO_PIN_3 0x0008
#define GPIO_PIN_4 0x0010
#define GPIO_PIN_5 0x0020
#define GPIO_PIN_6 0x0040
#define GPIO_PIN_7 0x0080
#define GPIO_PIN_8 0x0100
#define GPIO_PIN_9 0x0200
#define GPIO_PIN_11 0x0800
#define GPIO_PIN_12 0x1000
#define GPIO_PIN_13 0x2000
#define GPIO_PIN_14 0x4000
#define GPIO_PIN_15 0x8000

typedef struct {
    uint32_t number, counter, reload;
    struct { uint32_t Prescaler; } Init;
} TIM_HandleTypeDef;
#define TIM_CHANNEL_1 0
#define TIM_IT_UPDATE 1
#define __HAL_TIM_GET_AUTORELOAD(htim) ((htim)->reload)
#define __HAL_TIM_GET_COUNTER(htim) ((htim)->counter)
#define __HAL_TIM_SET_COUNTER(htim, value) ((htim)->counter = (value))
#define __HAL_TIM_CLEAR_IT(htim, interrupt) ((void)(htim))
#define __HAL_TIM_SET_COMPARE(htim, channel, value) host.compare(host.context, (htim)->number, (channel), (value))

typedef struct { int number; } ADC_HandleTypeDef, I2C_HandleTypeDef, IWDG_HandleTypeDef, SPI_HandleTypeDef;

/* The clocks: accepted, and not simulated. */
typedef struct {
    uint32_t OscillatorType, HSEState, HSEPredivValue, HSIState, LSIState;
    struct { uint32_t PLLState, PLLSource, PLLMUL; } PLL;
} RCC_OscInitTypeDef;
typedef struct { uint32_t ClockType, SYSCLKSource, AHBCLKDivider, APB1CLKDivider, APB2CLKDivider; } RCC_ClkInitTypeDef;
typedef struct { uint32_t PeriphClockSelection, AdcClockSelection, UsbClockSelection; } RCC_PeriphCLKInitTypeDef;
enum {
    RCC_OSCILLATORTYPE_LSI, RCC_OSCILLATORTYPE_HSE, RCC_HSE_ON, RCC_HSE_PREDIV_DIV1, RCC_HSI_ON, RCC_LSI_ON, RCC_PLL_ON,
    RCC_PLLSOURCE_HSE, RCC_PLL_MUL9, RCC_CLOCKTYPE_HCLK, RCC_CLOCKTYPE_SYSCLK, RCC_CLOCKTYPE_PCLK1, RCC_CLOCKTYPE_PCLK2,
    RCC_SYSCLKSOURCE_PLLCLK, RCC_SYSCLK_DIV1, RCC_HCLK_DIV2, FLASH_LATENCY_2, RCC_PERIPHCLK_ADC, RCC_PERIPHCLK_USB,
    RCC_ADCPCLK2_DIV4, RCC_USBCLKSOURCE_PLL_DIV1_5,
};
#define HAL_RCC_OscConfig(init) ((void)(init), HAL_OK)
#define HAL_RCC_ClockConfig(init, latency) ((void)(init), HAL_OK)
#define HAL_RCCEx_PeriphCLKConfig(init) ((void)(init), HAL_OK)
#define HAL_RCC_GetHCLKFreq() 72000000U

/* What the firmware does to the outside. Every entry has to be set before the firmware runs. */
struct host {
    void *context;
    uint32_t (*tick)(void *);
    void (*delay)(void *, uint32_t milliseconds);
    void (*write_pin)(void *, char port, uint16_t pin, int high);
    int (*read_pin)(void *, char port, uint16_t pin);
    void (*timer)(void *, uint32_t number, int running);
    void (*compare)(void *, uint32_t number, uint32_t channel, uint32_t value);
    void (*spi_receive)(void *, uint8_t *data, uint16_t size);
    void (*i2c_write)(void *, uint16_t address, uint16_t memory, const uint8_t *data, uint16_t size);
    void (*usb_send)(void *, const uint8_t *data, uint16_t size);
    void (*log)(void *, char);
    void (*watchdog)(void *);
};
extern struct host host;

#define HAL_Init() ((void)0)
#define HAL_GetTick() host.tick(host.context)
#define HAL_Delay(milliseconds) host.delay(host.context, (milliseconds))
#define HAL_GPIO_WritePin(port, pin, state) host.write_pin(host.context, (port)->name, (pin), (state))
#define HAL_GPIO_ReadPin(port, pin) host.read_pin(host.context, (port)->name, (pin))
#define HAL_TIM_Base_Start_IT(htim) host.timer(host.context, (htim)->number, 1)
#define HAL_TIM_Base_Stop_IT(htim) host.timer(host.context, (htim)->number, 0)
#define HAL_TIM_PWM_Start(htim, channel) host.timer(host.context, (htim)->number, 1)
#define HAL_SPI_Receive_IT(hspi, data, size) host.spi_receive(host.context, (data), (size))
#define HAL_I2C_Mem_Write(hi2c, address, memory, memory_size, data, size, timeout) \
    host.i2c_write(host.context, (address), (memory), (data), (size))
#define HAL_IWDG_Refresh(hiwdg) host.watchdog(host.context)
#define HAL_ADCEx_Calibration_Start(hadc) ((void)(hadc))
#define HAL_ADC_Start_DMA(hadc, data, length) ((void)(data)) /* The host writes into `RTD_ADC_REGISTER`. */
#define ITM_SendChar(character) host.log(host.context, (char)(character))
#define __disable_irq() ((void)0)
