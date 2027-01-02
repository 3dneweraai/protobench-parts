#include <Adafruit_HTU21DF.h>
Adafruit_HTU21DF htu;

void setup() {
  Serial.begin(9600);
  htu.begin();
}

void loop() {
  Serial.print(htu.readTemperature());
  Serial.print(" C  ");
  Serial.println(htu.readHumidity());
  delay(1000);
}
