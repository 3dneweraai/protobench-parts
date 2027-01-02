// Shuts the window when it rains, and opens it when it is dry again.
#include <Servo.h>

const int RAIN_PIN = 2;
const int WINDOW_PIN = 9;

Servo window;
bool wasRaining = false;

void setup() {
  Serial.begin(9600);
  pinMode(RAIN_PIN, INPUT);
  window.attach(WINDOW_PIN);
  window.write(90);
}

void loop() {
  bool isRaining = digitalRead(RAIN_PIN) == LOW;
  if (isRaining != wasRaining) {
    window.write(isRaining ? 20 : 90);
    Serial.println(isRaining ? "it rains" : "it stopped");
    wasRaining = isRaining;
  }
  delay(50);
}
