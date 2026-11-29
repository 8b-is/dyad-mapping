// esp32s3_optical_nomad.ino
// Sovereign Zero-Float ESP32-S3 Optical LoRA, Zero-DC TN Shutter, Dichoptic AS7341,
// 5-Axis 25 kHz Directional Wind & Forest Nomad Stride-Commit Firmware.
// Strictly integer arithmetic (Q16.16 fixed-point, zero float/double operations).

#include <Arduino.h>
#include <Wire.h>
#include <Adafruit_AS7341.h>
#include "esp_timer.h"
#include "driver/gpio.h"

// Optical Sync & Differential TN Shutter Pins (Zero-DC AC drive)
constexpr gpio_num_t PIN_SYNC_IRQ = GPIO_NUM_4;
constexpr gpio_num_t PIN_L_P      = GPIO_NUM_5;
constexpr gpio_num_t PIN_L_N      = GPIO_NUM_6;
constexpr gpio_num_t PIN_R_P      = GPIO_NUM_7;
constexpr gpio_num_t PIN_R_N      = GPIO_NUM_15;
constexpr int        PIN_ADC_DIFF = 1; // GPIO 1 (ADC1_CH0 <- MCP6004 1650mV ref)

// Spectral LED 20 kHz PWM Pins (logic-level N-MOSFET gates via 100R)
constexpr int PIN_LED_WARM = 16; // 2700K (+1 Amber/Warm spectral rail)
constexpr int PIN_LED_COLD = 17; // 6500K (-1 Blue/Cold spectral rail)
constexpr int PIN_LED_UV   = 18; // 405nm (Optical-brightener UV clock carrier)

// 5-Axis 25 kHz Silent PWM Fan Array [N, E, S, W, Top -Z Downdraft]
constexpr int PIN_WIND_N   = 19;
constexpr int PIN_WIND_E   = 20;
constexpr int PIN_WIND_S   = 21;
constexpr int PIN_WIND_W   = 47;
constexpr int PIN_WIND_TOP = 48;

Adafruit_AS7341 as7341;

volatile int8_t  target_weight   = -1;   // {-1, 0, +1}
volatile bool    ac_polarity     = false;
volatile int32_t dc_bias_accum_l = 0;    // Must stay 0 across balanced AC cycles
volatile int32_t dc_bias_accum_r = 0;
volatile bool    airborne_phase  = false;

static int32_t latent_w_q16 = -32768; // -0.5 in Q16.16
static uint8_t wind_pwm[5]  = {140, 140, 0, 0, 48};

esp_timer_handle_t phase_timer;
esp_timer_handle_t carrier_timer;

inline void IRAM_ATTR drive_shutter_zero_dc(
    gpio_num_t p, gpio_num_t n, bool open, bool pol, volatile int32_t *dc_acc
) {
    if (open) {
        gpio_set_level(p, 0);
        gpio_set_level(n, 0);
    } else {
        gpio_set_level(p, pol ? 1 : 0);
        gpio_set_level(n, pol ? 0 : 1);
        *dc_acc += pol ? 1 : -1;
    }
}

void IRAM_ATTR on_carrier_tick(void* arg) {
    ac_polarity = !ac_polarity;
    int8_t w = target_weight;
    drive_shutter_zero_dc(PIN_L_P, PIN_L_N, (w ==  1), ac_polarity, &dc_bias_accum_l);
    drive_shutter_zero_dc(PIN_R_P, PIN_R_N, (w == -1), ac_polarity, &dc_bias_accum_r);
}

void IRAM_ATTR on_half_frame(void* arg) {
    // Invert rails in t- (T/2 = 4166 us at 120 Hz) for lock-in differential detection
    int8_t w = target_weight;
    drive_shutter_zero_dc(PIN_L_P, PIN_L_N, (w == -1), ac_polarity, &dc_bias_accum_l);
    drive_shutter_zero_dc(PIN_R_P, PIN_R_N, (w ==  1), ac_polarity, &dc_bias_accum_r);
}

void IRAM_ATTR on_optical_sync() {
    esp_timer_stop(phase_timer);
    int8_t w = target_weight;
    drive_shutter_zero_dc(PIN_L_P, PIN_L_N, (w ==  1), ac_polarity, &dc_bias_accum_l);
    drive_shutter_zero_dc(PIN_R_P, PIN_R_N, (w == -1), ac_polarity, &dc_bias_accum_r);
    esp_timer_start_once(phase_timer, 4166);
}

inline int8_t step_embodied_q16(int32_t &latent_q16, int32_t opt_grad_q16, int32_t wind_fb_q16, int32_t wind_top_q16, bool airborne) {
    if (airborne) {
        int32_t decay = (int32_t)(((int64_t)wind_top_q16 * (int64_t)latent_q16) >> 19);
        int32_t next  = latent_q16 + (opt_grad_q16 >> 4) + (wind_fb_q16 >> 5) - decay;
        if (next > 78643) next = 78643;
        if (next < -78643) next = -78643;
        latent_q16 = next;
    }
    if (latent_q16 > 22938) return 1;
    if (latent_q16 < -22938) return -1;
    return 0;
}

void setup() {
    Serial.begin(921600);
    Wire.begin(8, 9, 400000);

    gpio_num_t outs[] = {PIN_L_P, PIN_L_N, PIN_R_P, PIN_R_N};
    for (auto pin : outs) {
        gpio_reset_pin(pin);
        gpio_set_direction(pin, GPIO_MODE_OUTPUT);
    }

    // 20 kHz flicker-free spectral PWM
    ledcAttach(PIN_LED_WARM, 20000, 8);
    ledcAttach(PIN_LED_COLD, 20000, 8);
    ledcAttach(PIN_LED_UV,   20000, 8);

    // 25 kHz silent 5-axis wind PWM
    int wind_pins[5] = {PIN_WIND_N, PIN_WIND_E, PIN_WIND_S, PIN_WIND_W, PIN_WIND_TOP};
    for (int i = 0; i < 5; i++) {
        ledcAttach(wind_pins[i], 25000, 8);
        ledcWrite(wind_pins[i], wind_pwm[i]);
    }

    if (!as7341.begin()) {
        Serial.println("WARN:AS7341_NOT_FOUND_FALLBACK_ADC1");
    } else {
        as7341.setATIME(10);
        as7341.setASTEP(99);
        as7341.setGain(AS7341_GAIN_16X);
    }

    esp_timer_create_args_t p_args = { .callback = &on_half_frame, .name = "phase" };
    esp_timer_create(&p_args, &phase_timer);

    esp_timer_create_args_t c_args = { .callback = &on_carrier_tick, .name = "carrier" };
    esp_timer_create(&c_args, &carrier_timer);
    esp_timer_start_periodic(carrier_timer, 250); // 2 kHz zero-DC AC square carrier

    pinMode(PIN_SYNC_IRQ, INPUT);
    attachInterrupt(digitalPinToInterrupt(PIN_SYNC_IRQ), on_optical_sync, RISING);
}

void loop() {
    // Host command grammar:
    //   "W:<+1|-1|0>,WARM:<0-255>,COLD:<0-255>,UV:<0-255>,WN:<0-255>,WE:<0-255>,WS:<0-255>,WW:<0-255>,WT:<0-255>,AIR:<0|1>"
    if (Serial.available()) {
        String line = Serial.readStringUntil('\n');
        int w_val, warm, cold, uv, wn, we, ws, ww, wt, air;
        if (sscanf(line.c_str(), "W:%d,WARM:%d,COLD:%d,UV:%d,WN:%d,WE:%d,WS:%d,WW:%d,WT:%d,AIR:%d",
                   &w_val, &warm, &cold, &uv, &wn, &we, &ws, &ww, &wt, &air) == 10) {
            target_weight = constrain(w_val, -1, 1);
            ledcWrite(PIN_LED_WARM, constrain(warm, 0, 255));
            ledcWrite(PIN_LED_COLD, constrain(cold, 0, 255));
            ledcWrite(PIN_LED_UV,   constrain(uv,   0, 255));
            uint8_t nw[5] = {
                (uint8_t)constrain(wn, 0, 255),
                (uint8_t)constrain(we, 0, 255),
                (uint8_t)constrain(ws, 0, 255),
                (uint8_t)constrain(ww, 0, 255),
                (uint8_t)constrain(wt, 0, 255)
            };
            int wind_pins[5] = {PIN_WIND_N, PIN_WIND_E, PIN_WIND_S, PIN_WIND_W, PIN_WIND_TOP};
            for (int i = 0; i < 5; i++) {
                wind_pwm[i] = nw[i];
                ledcWrite(wind_pins[i], wind_pwm[i]);
            }
            airborne_phase = (air != 0);
        }
    }

    int32_t raw_adc = analogRead(PIN_ADC_DIFF); // 0..4095 -> mV = (raw_adc * 3300) / 4095
    int32_t mv_diff = ((raw_adc * 3300) / 4095) - 1650;

    uint16_t readings[12];
    uint16_t warm_630 = 0, cold_445 = 0, uv_515 = 0;
    int32_t net_q16 = (mv_diff << 16) / 1650;
    if (as7341.readAllChannels(readings)) {
        cold_445 = readings[AS7341_CHANNEL_445nm_F2];
        uv_515   = readings[AS7341_CHANNEL_515nm_F4];
        warm_630 = readings[AS7341_CHANNEL_630nm_F7];
        int32_t denom = (int32_t)warm_630 + (int32_t)cold_445 + 1;
        net_q16 = (((int32_t)warm_630 - (int32_t)cold_445) << 16) / denom;
    }

    int32_t wind_fb_q16  = (((int32_t)wind_pwm[0] - (int32_t)wind_pwm[2]) << 16) / 255;
    int32_t wind_top_q16 = ((int32_t)wind_pwm[4] << 16) / 255;
    int8_t  nomad_trit   = step_embodied_q16(latent_w_q16, net_q16, wind_fb_q16, wind_top_q16, airborne_phase);

    Serial.printf("SPEC_Q16|W:%d|NOMAD:%d|MV:%ld|NET_Q16:%ld|WARM:%u|COLD:%u|UV:%u|WIND:[%u,%u,%u,%u,%u]|DC:[%ld,%ld]\n",
                  target_weight, nomad_trit, (long)mv_diff, (long)net_q16,
                  warm_630, cold_445, uv_515,
                  wind_pwm[0], wind_pwm[1], wind_pwm[2], wind_pwm[3], wind_pwm[4],
                  (long)dc_bias_accum_l, (long)dc_bias_accum_r);
    delay(40);
}
