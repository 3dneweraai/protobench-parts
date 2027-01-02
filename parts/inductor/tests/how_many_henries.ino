// A coil and a capacitor of 1 uF ring when a pin lets go of them, and half a
// turn is pi times the root of both: of its time comes the inductance.
void setup() { Serial.begin(9600); }

void loop() {
  pinMode(8, OUTPUT);
  digitalWrite(8, HIGH);
  delay(5);
  digitalWrite(8, LOW);
  pinMode(8, INPUT);
  float half = pulseIn(11, HIGH, 5000) / PI;
  Serial.print(half * half / 1000, 1);
  Serial.println(" mH");
  delay(300);
}
