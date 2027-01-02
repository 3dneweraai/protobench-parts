#include <IRremote.hpp>

void setup() {
  Serial.begin(9600);
  IrReceiver.begin(2);
}

void loop() {
  if (!IrReceiver.decode()) return;
  int key = IrReceiver.decodedIRData.command;
  Serial.println(key);
  IrReceiver.resume();
}
