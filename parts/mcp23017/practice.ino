#include <Adafruit_MCP23X17.h>
Adafruit_MCP23X17 more;

void setup() {
  more.begin_I2C(0x20);
  more.pinMode(0, OUTPUT);
  more.pinMode(8, INPUT_PULLUP);
}

void loop() {
  more.digitalWrite(0, !more.digitalRead(8));
}
