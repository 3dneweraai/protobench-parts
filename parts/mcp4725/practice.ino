#include <Adafruit_MCP4725.h>
Adafruit_MCP4725 dac;

void setup() {
  dac.begin(0x60);
}

void loop() {
  for (int level = 0; level < 4096; level += 32) {
    dac.setVoltage(level, false);
    delay(10);
  }
}
