// A transistor cuts the current of a coil 31 thousand times a second, and each
// time it goes on through the diode, to more volts than it came from.
void setup() {
  Serial.begin(9600);
  TCCR2B = (TCCR2B & 0xF8) | 1;
  analogWrite(3, 128);
}

void loop() {
  Serial.print(analogRead(A0) * 10 / 1023.0, 1);
  Serial.println(" V");
  delay(300);
}
