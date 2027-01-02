const int RAIN_PIN = 2;
bool wasWet = false;

void setup() {
  Serial.begin(9600);
  pinMode(RAIN_PIN, INPUT);
}

void loop() {
  bool isWet = digitalRead(RAIN_PIN) == LOW;
  if (isWet != wasWet) {
    Serial.println(isWet ? "Rain" : "Dry");
  }
  wasWet = isWet;
  delay(100);
}
