#include <Wire.h>
#include <MCP4725.h>
MCP4725 dac(0x60);

void setup() {
  Serial.begin(115200);
  Wire.begin();
  Serial.println(dac.begin() ? "found" : "nobody");
  dac.writeDAC(819, true);
  unsigned long from = millis();
  while (!dac.ready()) {}
  Serial.print("kept in ");
  Serial.println(millis() - from);
  dac.setVoltage(2.0);
  Serial.print(dac.readDAC());
  Serial.print(" now, ");
  Serial.print(dac.readEEPROM());
  Serial.println(" kept");
}

void loop() {}
