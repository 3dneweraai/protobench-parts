#include <Adafruit_MCP4725.h>
const int LEVELS[] = {0, 1024, 3072, 4095};
Adafruit_MCP4725 dac;

void setup() {
  Serial.begin(115200);
  Serial.println(dac.begin(0x60) ? "found" : "nobody");
}

void loop() {
  for (int level : LEVELS) {
    dac.setVoltage(level, false);
    delay(100);
    Serial.print(level);
    Serial.print(" is ");
    Serial.println(analogRead(A0));
  }
}
