const int SENSOR_POWER = 7;
const int SENSOR_PIN = A0;

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_POWER, OUTPUT);
}

void loop() {
  digitalWrite(SENSOR_POWER, HIGH);
  delay(10);
  int level = analogRead(SENSOR_PIN);
  digitalWrite(SENSOR_POWER, LOW);

  Serial.print(level);
  Serial.println(level > 100 ? " Water!" : " Dry");
  delay(1000);
}
