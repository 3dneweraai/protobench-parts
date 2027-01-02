#include <Adafruit_TCS34725.h>
Adafruit_TCS34725 eye(TCS34725_INTEGRATIONTIME_50MS,
                      TCS34725_GAIN_4X);

void setup() {
  Serial.begin(9600);
  eye.begin();
}

void loop() {
  float red, green, blue;
  eye.getRGB(&red, &green, &blue);
  Serial.print(red, 0);
  Serial.print(" ");
  Serial.print(green, 0);
  Serial.print(" ");
  Serial.println(blue, 0);
  delay(500);
}
