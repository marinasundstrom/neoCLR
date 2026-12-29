"""Submit duplicate requests to a disposable shipping sample and verify the database row."""
import argparse
import os
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection
from threading import Barrier
from urllib.parse import urlencode
from uuid import uuid4
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("http_port", type=int)
    parser.add_argument("postgres_container", help="local PostgreSQL container with the shipping database")
    args = parser.parse_args()
    key = uuid4().hex
    with_login = HTTPConnection("127.0.0.1", args.http_port, timeout=30)
    try:
        form = urlencode({"username": "customer", "password": os.environ["SHIPPING_DEMO_PASSWORD"]})
        with_login.request("POST", "/login", form, {"Content-Type": "application/x-www-form-urlencoded"})
        login = with_login.getresponse()
        assert login.status == 303
        cookie = login.getheader("Set-Cookie").split(";", 1)[0]
        login.read()
    finally:
        with_login.close()

    def post(keys, country="SE", grams=2500, barrier=None):
        connection = HTTPConnection("127.0.0.1", args.http_port, timeout=30)
        body = urlencode({"country": country, "grams": grams}).encode()
        try:
            if barrier:
                barrier.wait(timeout=10)
            connection.putrequest("POST", "/api/shipments")
            connection.putheader("Cookie", cookie)
            for value in keys:
                connection.putheader("Idempotency-Key", value)
            connection.putheader("Content-Type", "application/x-www-form-urlencoded")
            connection.putheader("Content-Length", str(len(body)))
            connection.endheaders(body)
            response = connection.getresponse()
            return response.status, response.read().decode()
        finally:
            connection.close()

    for keys in ([], [key, key], ["invalid key"]):
        assert post(keys)[0] == 400
    assert post([key], grams=0)[0] == 400
    assert post([key], country="ZZ")[0] == 400
    barrier = Barrier(2)
    with ThreadPoolExecutor(max_workers=2) as pool:
        first, second = pool.map(lambda _: post([key], barrier=barrier), range(2))
    assert first[0] == 201 and first[1].isdigit() and second == first, (first, second)
    assert post([key], country="se", grams="02500") == first
    assert post([key], grams=2501)[0] == 409
    assert post([key], country="US")[0] == 409
    distinct = post([key + "b"])
    assert distinct[0] == 201 and distinct[1].isdigit() and distinct != first

    # Only the two random keys created by this run are inspected.
    query = ("SELECT shipment_id, country_code, grams FROM shipping_submissions "
             f"WHERE customer_subject = 'customer' AND request_key IN ('customer:{key}', 'customer:{key}b') ORDER BY request_key")
    stored = subprocess.check_output(["docker", "exec", args.postgres_container, "psql",
                                     "-U", "postgres", "-d", "shipping", "-Atc", query], text=True)
    assert stored.splitlines() == [first[1] + "|SE|2500", distinct[1] + "|SE|2500"], stored
    print(f"Duplicate submissions returned shipment {first[1]}; PostgreSQL contains one row for that key.")


if __name__ == "__main__":
    main()
