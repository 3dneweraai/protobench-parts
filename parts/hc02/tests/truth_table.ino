// Goes through all its two inputs can be, and writes what comes out.
void setup() {
  Serial.begin(9600);
  pinMode(2, OUTPUT);
  pinMode(3, OUTPUT);
  pinMode(4, INPUT);
}

void loop() {
  for (int n = 0; n < 4; n++) {
    digitalWrite(2, n & 1);
    digitalWrite(3, n >> 1);
    delay(5);
    Serial.print(n & 1);
    Serial.print(" ");
    Serial.print(n >> 1);
    Serial.print(" -> ");
    Serial.println(digitalRead(4));
    delay(500);
  }
}
