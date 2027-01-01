const int X_PIN = A0;
const int Y_PIN = A1;
const int BUTTON_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  int x = analogRead(X_PIN);
  int y = analogRead(Y_PIN);

  // Near the middle it is at rest.
  if (x < 400) Serial.print("left ");
  if (x > 624) Serial.print("right ");
  if (y < 400) Serial.print("up ");
  if (y > 624) Serial.print("down ");
  if (digitalRead(BUTTON_PIN) == LOW) Serial.print("pressed");
  Serial.println();
  delay(200);
}
