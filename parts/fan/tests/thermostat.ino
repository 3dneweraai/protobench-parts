// Turns the fan on at 30 degrees, and off again at 27.
const int FAN_PIN = 3;
const int SENSOR_PIN = A0;

bool isOn = false;

float celsius() {
  // An NTC of 10 k to GND, with a resistor of 10 k to 5 V.
  float ratio = 1023.0 / analogRead(SENSOR_PIN) - 1.0;
  float ohms = 10000.0 / ratio;
  return 1.0 / (log(ohms / 10000.0) / 3950.0 + 1.0 / 298.15) - 273.15;
}

void setup() {
  Serial.begin(9600);
  pinMode(FAN_PIN, OUTPUT);
}

void loop() {
  float now = celsius();
  if (!isOn && now > 30) {
    isOn = true;
    Serial.println("on");
  } else if (isOn && now < 27) {
    isOn = false;
    Serial.println("off");
  }
  digitalWrite(FAN_PIN, isOn);
  delay(100);
}
