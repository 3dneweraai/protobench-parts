void setup() {
  Serial.begin(9600);
  pinMode(8, OUTPUT);
  pinMode(2, INPUT_PULLUP);
}
void loop() {
  digitalWrite(8, !digitalRead(8));
  delay(500);
  bool dark = digitalRead(2);
  Serial.println(dark ? "no" : "ok");
}
