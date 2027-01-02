#include <Adafruit_HTU21DF.h>
Adafruit_HTU21DF htu;

void setup() {
  Serial.begin(115200);
  Serial.println(htu.begin() ? "found" : "nobody");
}

void loop() {
  Serial.print(htu.readTemperature());
  Serial.print(" C, ");
  Serial.print(htu.readHumidity());
  Serial.println(" %");
  delay(50);
}
