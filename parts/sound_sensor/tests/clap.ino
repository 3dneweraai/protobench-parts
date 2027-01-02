// Two claps within a second turn the light on, or off. One alone does nothing.
const int SOUND_PIN = 2;
const int LIGHT_PIN = 8;

unsigned long lastClap = 0;
bool isOn = false;

void setup() {
  Serial.begin(9600);
  pinMode(SOUND_PIN, INPUT);
  pinMode(LIGHT_PIN, OUTPUT);
}

void loop() {
  if (digitalRead(SOUND_PIN) == LOW) {
    unsigned long now = millis();
    if (now - lastClap > 1000) {
      Serial.println("one");
      lastClap = now;
    } else {
      isOn = !isOn;
      digitalWrite(LIGHT_PIN, isOn);
      Serial.println("two");
      lastClap = 0;
    }
    // The rest of the same clap.
    delay(150);
  }
}
