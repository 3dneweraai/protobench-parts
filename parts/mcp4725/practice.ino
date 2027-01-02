#include <Adafruit_MCP4725.h>
Adafruit_MCP4725 dac;

void setup() {
  dac.begin(0x60);
}

void loop() {
  for (int out = 0; out < 4096; out += 32) {
    dac.setVoltage(out, false);
    delay(10);
  }
}
