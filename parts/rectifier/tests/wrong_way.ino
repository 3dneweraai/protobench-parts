// Says, in thousandths of a volt, how much each of two diodes keeps.
const int FIRST = A0;
const int SECOND = A1;

int millivolts(int pin) {
  return 5000L * analogRead(pin) / 1023;
}

void setup() {
  Serial.begin(9600);
}

void loop() {
  Serial.print(5000 - millivolts(FIRST));
  Serial.print(" ");
  Serial.println(5000 - millivolts(SECOND));
  delay(500);
}
