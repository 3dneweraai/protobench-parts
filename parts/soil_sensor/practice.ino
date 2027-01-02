const int SENSOR_VCC = 7;
const int SENSOR_PIN = A0;
const int DRY = 700;

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_VCC, OUTPUT);
}

void loop() {
  digitalWrite(SENSOR_VCC, HIGH);
  delay(10);
  int soil = analogRead(SENSOR_PIN);
  digitalWrite(SENSOR_VCC, LOW);

  Serial.print(soil);
  Serial.println(soil > DRY ? " Water me" : " Fine");
  delay(1000);
}
