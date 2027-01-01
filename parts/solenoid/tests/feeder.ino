// Drops a pinch of food at the press of a button: a short pull, and then a
// rest, for the coil gets hot.
const int SOLENOID_PIN = 3;
const int BUTTON_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(SOLENOID_PIN, OUTPUT);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  if (digitalRead(BUTTON_PIN) == LOW) {
    digitalWrite(SOLENOID_PIN, HIGH);
    delay(200);
    digitalWrite(SOLENOID_PIN, LOW);
    Serial.println("fed");
    delay(1000);
  }
}
