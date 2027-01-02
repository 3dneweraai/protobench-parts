// A laser on one side of a door and a light sensor on the other. Counts who
// goes by.
const int LASER_PIN = 8;
const int SENSOR_PIN = A0;

int dark = 0;
int count = 0;
bool isCut = false;

void setup() {
  Serial.begin(9600);
  pinMode(LASER_PIN, OUTPUT);

  // What the sensor reads with the laser off, and with it on.
  digitalWrite(LASER_PIN, LOW);
  delay(200);
  dark = analogRead(SENSOR_PIN);
  digitalWrite(LASER_PIN, HIGH);
  delay(200);
  Serial.println("ready");
}

void loop() {
  bool wasCut = isCut;
  isCut = analogRead(SENSOR_PIN) < 500;
  if (isCut && !wasCut) {
    count++;
    Serial.print("gone by: ");
    Serial.println(count);
  }
  delay(20);
}
