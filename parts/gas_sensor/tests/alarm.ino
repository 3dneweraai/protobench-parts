// Turns a fan on, by a relay, when there is more gas than the trimmer says, and
// off only when the air is well clean.
const int GAS_PIN = A0;
const int ALARM_PIN = 2;
const int FAN_PIN = 7;
const int FINE = 300;

bool isOn = false;

void setup() {
  Serial.begin(9600);
  pinMode(ALARM_PIN, INPUT);
  pinMode(FAN_PIN, OUTPUT);
}

void loop() {
  int gas = analogRead(GAS_PIN);
  if (!isOn && digitalRead(ALARM_PIN) == LOW) {
    isOn = true;
    Serial.println("gas!");
  } else if (isOn && gas < FINE) {
    isOn = false;
    Serial.println("clean");
  }
  digitalWrite(FAN_PIN, isOn);
  delay(100);
}
