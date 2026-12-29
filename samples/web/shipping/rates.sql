CREATE TABLE IF NOT EXISTS shipping_rates (
    country_code text PRIMARY KEY CHECK (country_code ~ '^[A-Z]{2}$'),
    currency_code text NOT NULL CHECK (currency_code IN ('SEK', 'USD', 'EUR')),
    price_per_kg numeric(8,2) NOT NULL CHECK (price_per_kg > 0 AND price_per_kg <> 'NaN')
);

INSERT INTO shipping_rates (country_code, currency_code, price_per_kg)
VALUES ('SE', 'SEK', 48.00), ('US', 'USD', 6.00), ('FR', 'EUR', 5.20)
ON CONFLICT (country_code) DO NOTHING;
