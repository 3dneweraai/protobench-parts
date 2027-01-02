#include <Wire.h>
#include <MCP23017.h>
MCP23017 more(0x27);

void setup() {
  Serial.begin(115200);
  Wire.begin();
  more.init();
  more.portMode(MCP23017Port::A, 0);
  more.portMode(MCP23017Port::B, 0xFF, 0xFF, 0xFF);
}

void loop() {
  byte held = more.readPort(MCP23017Port::B);
  more.writePort(MCP23017Port::A, held);
  Serial.println(held);
  delay(20);
}
