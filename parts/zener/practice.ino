const int GUARDED = A0;

void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.println(analogRead(GUARDED) * 5.0 / 1023);
  delay(500);
}
