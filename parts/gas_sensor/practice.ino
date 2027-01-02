const int GAS_PIN = A0;
const int TOO_MUCH = 400;

void setup() {
  Serial.begin(9600);
}

void loop() {
  int gas = analogRead(GAS_PIN);
  Serial.print(gas);
  Serial.println(gas > TOO_MUCH ? " Open the window!" : "");
  delay(500);
}
