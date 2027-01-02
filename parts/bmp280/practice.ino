#include <Adafruit_BMP280.h>
Adafruit_BMP280 bmp;

void setup() {
  Serial.begin(9600);
  bmp.begin(0x76);
}

void loop() {
  Serial.print(bmp.readTemperature());
  Serial.print(" C  ");
  Serial.print(bmp.readPressure() / 100);
  Serial.println(" hPa");
  delay(1000);
}
