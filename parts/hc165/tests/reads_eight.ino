const int LOAD = 8;
const int CLOCK = 7;
const int DATA = 12;

void setup() {
  Serial.begin(9600);
  pinMode(LOAD, OUTPUT);
  pinMode(CLOCK, OUTPUT);
  pinMode(DATA, INPUT);
  digitalWrite(LOAD, HIGH);
}

void loop() {
  digitalWrite(LOAD, LOW);
  digitalWrite(LOAD, HIGH);
  for (int n = 7; n >= 0; n--) {
    Serial.print(digitalRead(DATA));
    digitalWrite(CLOCK, HIGH);
    digitalWrite(CLOCK, LOW);
  }
  Serial.println();
  delay(500);
}
