#include <I2C_eeprom.h>
I2C_eeprom memory(0x50, I2C_DEVICESIZE_24LC256);
const char words[] = "It goes over the end of a page, and is read back in one piece.";

void setup() {
  Serial.begin(115200);
  Serial.println(memory.begin() ? "found" : "nobody");
  memory.writeBlock(100, (const uint8_t *)words, sizeof(words));
  char back[sizeof(words)];
  memory.readBlock(100, (uint8_t *)back, sizeof(back));
  Serial.println(back);
  Serial.println(memory.readByte(99));
  memory.updateByte(32767, 42);
  Serial.println(memory.readByte(32767));
  Serial.println(memory.determineSize());
}

void loop() {}
