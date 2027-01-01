/* The functions of the Bluetooth stack that the firmware calls. */
#include <string.h>
#include <zephyr/bluetooth/bluetooth.h>

#include "soc.h"

int bt_enable(bt_ready_cb_t ready)
{
    return 0;
}

int bt_le_oob_get_local(uint8_t id, struct bt_le_oob *oob)
{
    *oob = (struct bt_le_oob){ .addr = { BT_ADDR_LE_RANDOM, { { 0x01, 0x00, 0x00, 0x00, 0x00, 0xc0 } } } };
    return 0;
}

int bt_le_adv_start(const struct bt_le_adv_param *param, const struct bt_data *ad, size_t ad_len, const struct bt_data *sd,
                    size_t sd_len)
{
    uint8_t packet[31];
    size_t size = 0;

    for (size_t i = 0; i < ad_len; i++) {
        if (size + 2 + ad[i].data_len > sizeof(packet)) {
            return -EMSGSIZE;
        }
        packet[size++] = ad[i].data_len + 1;
        packet[size++] = ad[i].type;
        memcpy(&packet[size], ad[i].data, ad[i].data_len);
        size += ad[i].data_len;
    }
    soc_ask(SOC_ADV_START, param->interval_min, param->interval_max, packet, size);
    return 0;
}

int bt_le_adv_stop(void)
{
    soc_ask(SOC_ADV_STOP, 0, 0, NULL, 0);
    return 0;
}
