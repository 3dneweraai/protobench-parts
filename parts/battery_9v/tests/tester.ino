// Says how many volts the battery has, and when it is time for another.
const int BATTERY = A0;
const float LOW_VOLTS = 7.0;

void setup() {
  Serial.begin(9600);
}

void loop() {
  long sum = 0;
  for (int i = 0; i < 8; i++) sum += analogRead(BATTERY);
  // Two equal resistors halve it, for a pin stands 5 V.
  float volts = sum / 8 * 5.0 / 1023 * 2;
  Serial.print(volts);
  Serial.println(volts < LOW_VOLTS ? " V, low" : " V");
  delay(500);
}
