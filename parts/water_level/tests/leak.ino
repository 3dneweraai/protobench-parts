// Sounds when there is water on the floor. The sensor is fed by a pin, and only
// while it reads, so that it does not rust away.
const int SENSOR_POWER = 7;
const int SENSOR_PIN = A0;
const int BUZZER_PIN = 8;

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_POWER, OUTPUT);
  pinMode(BUZZER_PIN, OUTPUT);
}

void loop() {
  digitalWrite(SENSOR_POWER, HIGH);
  delay(10);
  int level = analogRead(SENSOR_PIN);
  digitalWrite(SENSOR_POWER, LOW);

  Serial.println(level);
  if (level > 80) tone(BUZZER_PIN, 1500);
  else noTone(BUZZER_PIN);
  delay(200);
}
