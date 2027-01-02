// Sounds while there is a flame, and says how near it is.
const int FLAME_PIN = 2;
const int LEVEL_PIN = A0;
const int BUZZER_PIN = 8;

bool wasFire = false;

void setup() {
  Serial.begin(9600);
  pinMode(FLAME_PIN, INPUT);
  pinMode(BUZZER_PIN, OUTPUT);
}

void loop() {
  bool isFire = digitalRead(FLAME_PIN) == LOW;
  int level = analogRead(LEVEL_PIN);
  if (isFire && !wasFire) {
    tone(BUZZER_PIN, 2000);
    Serial.print("fire, level ");
    Serial.println(level);
  } else if (!isFire && wasFire) {
    noTone(BUZZER_PIN);
    Serial.println("out");
  }
  wasFire = isFire;
  delay(50);
}
