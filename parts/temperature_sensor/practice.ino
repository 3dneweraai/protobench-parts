void setup() {
  Serial.begin(9600);
}

void loop() {
  int raw = analogRead(A0);
  raw = constrain(raw, 1, 1022);
  float r = (1023.0 - raw) / raw;
  float kelvin = 3950 / (13.248 + log(r));
  Serial.println(kelvin - 273.15);
  delay(500);
}
