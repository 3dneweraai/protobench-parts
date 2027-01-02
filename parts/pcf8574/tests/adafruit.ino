#include <Adafruit_PCF8574.h>
Adafruit_PCF8574 more;

void setup() {
  Serial.begin(115200);
  Serial.println(more.begin(0x20, &Wire) ? "found" : "nobody");
  more.pinMode(0, OUTPUT);
  more.pinMode(7, INPUT_PULLUP);
}

void loop() {
  more.digitalWrite(0, more.digitalRead(7));
}
