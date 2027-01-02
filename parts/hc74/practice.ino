// Each pulse turns it over.
void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
  pinMode(4, INPUT);
}

void loop() {
  digitalWrite(2, HIGH);
  digitalWrite(2, LOW);
  Serial.println(digitalRead(4));
  delay(500);
}
