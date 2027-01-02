void setup() { Serial.begin(9600); }

void loop() {
  pinMode(8, OUTPUT);
  digitalWrite(8, HIGH);
  delay(5);
  digitalWrite(8, LOW);
  pinMode(8, INPUT);
  float t = pulseIn(11, HIGH, 5000) / PI;
  Serial.println(t * t / 1000);
  delay(300);
}
