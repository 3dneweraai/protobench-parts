#include <Adafruit_MCP23X17.h>
Adafruit_MCP23X17 more;

void setup() {
  Serial.begin(115200);
  Serial.println(more.begin_I2C(0x20) ? "found" : "nobody");
  pinMode(2, INPUT);
  more.pinMode(0, OUTPUT);
  more.pinMode(8, INPUT_PULLUP);
  more.setupInterrupts(true, false, LOW);
  more.setupInterruptPin(8, CHANGE);
}

void loop() {
  if (digitalRead(2)) return;
  Serial.print("pin ");
  Serial.println(more.getLastInterruptPin());
  more.digitalWrite(0, !more.digitalRead(8));
}
