const int CELL = A0;

void setup() {
  Serial.begin(9600);
}

void loop() {
  float volts = analogRead(CELL) * 5.0 / 1023;
  Serial.print(volts);
  Serial.println(volts < 3.5 ? " V: charge it" : " V");
  delay(1000);
}
