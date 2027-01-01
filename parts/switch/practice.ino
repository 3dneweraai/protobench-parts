void setup() {
  Serial.begin(9600);
  pinMode(2, INPUT_PULLUP);
}

void loop() {
  bool on = digitalRead(2) == LOW;
  Serial.println(on ? "on" : "off");
  delay(500);
}
