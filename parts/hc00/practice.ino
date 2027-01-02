void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
  pinMode(3, OUTPUT);
}

void loop() {
  for (int n = 0; n < 4; n++) {
    digitalWrite(2, n & 1);
    digitalWrite(3, n >> 1);
    delay(500);
    Serial.print(String(n, BIN) + ": ");
    Serial.println(digitalRead(4));
  }
}
