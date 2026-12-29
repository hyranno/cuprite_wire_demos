/* A stand-in for the USB library of ST. */
#pragma once
#include "stm32f1xx_hal.h"
#include "usbd_def.h"
typedef struct { int unused; } USBD_CDC_ItfTypeDef;
