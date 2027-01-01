void setup() {}

void loop() {
  analogWrite(9, random(256));
  analogWrite(10, random(256));
  analogWrite(11, random(256));
  delay(1000);
}
