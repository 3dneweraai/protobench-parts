const int BUTTON_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(BUTTON_PIN, INPUT_PULLUP);
}

void loop() {
  Serial.print(analogRead(A0));
  Serial.print(" ");
  Serial.print(analogRead(A1));
  bool isUp = digitalRead(BUTTON_PIN) == HIGH;
  Serial.println(isUp ? "" : " pressed");
  delay(200);
}
