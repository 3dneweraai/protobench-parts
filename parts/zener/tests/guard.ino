// Says whether a machine of 12 V is on. The Zener keeps the pin from more than
// it stands.
const int MACHINE_PIN = 2;
bool wasOn = false;

void setup() {
  Serial.begin(9600);
  pinMode(MACHINE_PIN, INPUT);
}

void loop() {
  bool isOn = digitalRead(MACHINE_PIN);
  if (isOn != wasOn) Serial.println(isOn ? "machine on" : "machine off");
  wasOn = isOn;
  delay(20);
}
