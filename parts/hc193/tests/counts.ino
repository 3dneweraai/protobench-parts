// Gives it a pulse, and writes the number it is at.
void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
  digitalWrite(2, HIGH);
}

void loop() {
  digitalWrite(2, LOW);
  digitalWrite(2, HIGH);
  int count = 0;
  for (int bit = 0; bit < 4; bit++) {
    count += digitalRead(4 + bit) << bit;
  }
  Serial.println(count);
  delay(300);
}
