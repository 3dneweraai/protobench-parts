#include <QMC5883LCompass.h>
QMC5883LCompass compass;

void setup() {
  Serial.begin(115200);
  compass.init();
}

void loop() {
  compass.read();
  float turn = atan2(compass.getY(), compass.getX()) * 180 / PI;
  Serial.print(turn < 0 ? turn + 360 : turn, 0);
  Serial.println(" degrees");
  delay(50);
}
