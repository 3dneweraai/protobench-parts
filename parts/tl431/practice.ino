void setup() {
  Serial.begin(9600);
}

void loop() {
  float board = 2.495 * 1023 / analogRead(A0);
  Serial.print(board);
  Serial.println(" V on the 5V pin");
  delay(500);
}
