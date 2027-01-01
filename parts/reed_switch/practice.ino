void setup() {
  Serial.begin(9600);
  pinMode(2, INPUT_PULLUP);
}

void loop() {
  bool isShut = digitalRead(2) == LOW;
  Serial.println(isShut ? "shut" : "open");
  delay(500);
}
