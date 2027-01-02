const int TOO_MUCH = 400;

void setup() {
  Serial.begin(9600);
}

void loop() {
  int gas = analogRead(A0);
  if (gas > TOO_MUCH) Serial.print("Gas! ");
  Serial.println(gas);
  delay(500);
}
