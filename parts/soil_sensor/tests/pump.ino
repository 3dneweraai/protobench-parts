// Waters a plant that is thirsty. The sensor is fed by a pin, and only while it
// reads, so that it does not rust away.
const int SENSOR_VCC = 7;
const int SENSOR_PIN = A0;
const int PUMP_PIN = 8;
const int DRY = 800;
const int WET = 600;

bool isWatering = false;

int readSoil() {
  digitalWrite(SENSOR_VCC, HIGH);
  delay(10);
  int soil = analogRead(SENSOR_PIN);
  digitalWrite(SENSOR_VCC, LOW);
  return soil;
}

void setup() {
  Serial.begin(9600);
  pinMode(SENSOR_VCC, OUTPUT);
  pinMode(PUMP_PIN, OUTPUT);
}

void loop() {
  int soil = readSoil();
  if (soil > DRY) isWatering = true;
  if (soil < WET) isWatering = false;
  digitalWrite(PUMP_PIN, isWatering);
  Serial.println(soil);
  delay(200);
}
