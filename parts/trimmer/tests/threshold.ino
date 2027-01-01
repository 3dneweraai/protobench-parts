// The light goes on when A1 is over what the trimmer is set to.
void setup() {
  pinMode(LED_BUILTIN, OUTPUT);
  Serial.begin(9600);
}

void loop() {
  int limit = analogRead(A0);
  int reading = analogRead(A1);
  digitalWrite(LED_BUILTIN, reading > limit);
  Serial.println(limit);
  delay(50);
}
