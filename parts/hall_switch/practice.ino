const int SENSOR_PIN = 2;

volatile unsigned long passes = 0;

void count() {
  passes++;
}

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_PIN, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(SENSOR_PIN), count, FALLING);
}

void loop() {
  Serial.println(passes);
  delay(500);
}
