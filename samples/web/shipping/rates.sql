CREATE TABLE IF NOT EXISTS shipping_rates (
    country_code text PRIMARY KEY CHECK (country_code ~ '^[A-Z]{2}$'),
    currency_code text NOT NULL CHECK (currency_code IN ('SEK', 'USD', 'EUR')),
    price_per_kg numeric(8,2) NOT NULL CHECK (price_per_kg > 0 AND price_per_kg <> 'NaN')
);

INSERT INTO shipping_rates (country_code, currency_code, price_per_kg)
VALUES ('SE', 'SEK', 48.00), ('US', 'USD', 6.00), ('FR', 'EUR', 5.20)
ON CONFLICT (country_code) DO NOTHING;

CREATE TABLE IF NOT EXISTS shipping_submissions (
    shipment_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    request_key text COLLATE "C" NOT NULL UNIQUE,
    country_code text NOT NULL REFERENCES shipping_rates(country_code),
    grams integer NOT NULL CHECK (grams BETWEEN 1 AND 1000000)
);

-- Legacy submissions have no customer and do not appear in an account.
ALTER TABLE shipping_submissions ADD COLUMN IF NOT EXISTS customer_subject text;
CREATE INDEX IF NOT EXISTS shipping_submissions_customer_id
    ON shipping_submissions (customer_subject, shipment_id DESC);
