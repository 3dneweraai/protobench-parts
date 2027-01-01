#include <M2M_LM75A.h>
M2M_LM75A sensor;

void setup() {
  Serial.begin(115200);
  sensor.begin();
  sensor.setOsTripTemperature(40);
  sensor.setHysterisisTemperature(35);
  pinMode(2, INPUT);
  Serial.println(sensor.isConnected() ? "found" : "nobody");
}

void loop() {
  Serial.print(sensor.getTemperature());
  Serial.println(digitalRead(2) ? " C" : " C, too much");
  delay(100);
}
