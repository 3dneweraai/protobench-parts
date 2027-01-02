const int BATTERY = A0;

void setup() {
  Serial.begin(9600);
}

void loop() {
  float volts = analogRead(BATTERY) * 5.0 / 1023 * 2;
  Serial.println(volts);
  delay(1000);
}
