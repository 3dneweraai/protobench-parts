void setup() {}

void loop() {
  for (int speed = 80; speed < 256; speed++) {
    analogWrite(3, speed);
    delay(20);
  }
  analogWrite(3, 0);
  delay(2000);
}
