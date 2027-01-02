#include <Adafruit_BMP280.h>
Adafruit_BMP280 bmp;

void setup() {
  Serial.begin(115200);
  // By itself it looks for 0x77, where nobody is.
  Serial.println(bmp.begin() ? "two" : "nobody at 0x77");
  Serial.println(bmp.begin(0x76) ? "found" : "nobody");
}

void loop() {
  Serial.print(bmp.readTemperature());
  Serial.print(" C, ");
  Serial.print(bmp.readPressure() / 100);
  Serial.print(" hPa, ");
  Serial.print(bmp.readAltitude(1013.25), 0);
  Serial.println(" m");
  delay(200);
}
