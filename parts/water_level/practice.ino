void setup() {
  Serial.begin(9600);
  pinMode(7, OUTPUT);
}

void loop() {
  digitalWrite(7, HIGH);
  delay(10);
  int level = analogRead(A0);
  digitalWrite(7, LOW);

  if (level > 100) Serial.print("Water! ");
  Serial.println(level);
  delay(1000);
}
