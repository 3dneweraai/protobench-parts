#include <NewPing.h>
NewPing sonar(2, 3, 400);

void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.println(sonar.ping_cm());
  delay(100);
}
