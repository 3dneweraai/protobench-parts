#include <I2C_eeprom.h>
I2C_eeprom memory(0x50, I2C_DEVICESIZE_24LC256);

void setup() {
  Serial.begin(9600);
  memory.begin();
  byte starts = memory.readByte(0) + 1;
  memory.writeByte(0, starts);
  Serial.print("Starts: ");
  Serial.println(starts);
}

void loop() {
}
