void setup() {
  Serial.begin(9600);
  pinMode(7, OUTPUT);
}

void loop() {
  digitalWrite(7, HIGH);
  delay(10);
  int soil = analogRead(A0);
  digitalWrite(7, LOW);

  if (soil > 700) Serial.print("Water me: ");
  Serial.println(soil);
  delay(1000);
}
