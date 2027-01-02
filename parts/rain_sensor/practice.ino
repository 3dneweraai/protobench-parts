const int RAIN_PIN = 2;
bool wasRaining = false;

void setup() {
  Serial.begin(9600);
  pinMode(RAIN_PIN, INPUT);
}

void loop() {
  bool isRaining = digitalRead(RAIN_PIN) == LOW;
  if (isRaining != wasRaining) Serial.println(isRaining ? "It rains" : "It stopped");
  wasRaining = isRaining;
  delay(100);
}
