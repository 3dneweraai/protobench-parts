void setup() {
  Serial.begin(9600);
  pinMode(8, OUTPUT);
  pinMode(7, OUTPUT);
}

void loop() {
  digitalWrite(8, LOW);  // PL takes all eight
  digitalWrite(7, HIGH);
  digitalWrite(8, HIGH);
  int inputs = shiftIn(12, 7, MSBFIRST);
  Serial.println(inputs, BIN);
  delay(500);
}
