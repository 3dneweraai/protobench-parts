#include <Adafruit_TCS34725.h>
Adafruit_TCS34725 eye;

void setup() {
  Serial.begin(9600);
  eye.begin();
}

void loop() {
  float red, green, blue;
  eye.getRGB(&red, &green, &blue);
  bool isRed = red > green && red > blue;
  Serial.println(isRed ? "red" : "not red");
  delay(500);
}
