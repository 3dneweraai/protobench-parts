// Takes its input up and down, and writes what comes out.
void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
  pinMode(4, INPUT);
}

void loop() {
  for (int level = 0; level < 2; level++) {
    digitalWrite(2, level);
    delay(5);
    Serial.print(level);
    Serial.print(" -> ");
    Serial.println(digitalRead(4));
    delay(500);
  }
}
