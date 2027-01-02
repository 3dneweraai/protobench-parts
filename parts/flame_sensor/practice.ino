const int FLAME = 2;
const int LEVEL = A0;

void setup() {
  Serial.begin(9600);
  pinMode(FLAME, INPUT);
}

void loop() {
  // LOW is a flame.
  if (digitalRead(FLAME) == LOW) {
    Serial.print("Fire! ");
    Serial.println(1023 - analogRead(LEVEL));
  }
  delay(200);
}
