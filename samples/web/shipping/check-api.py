"""Check the HTML page and the two negotiated shipping representations."""
import json
import sys
import xml.etree.ElementTree as ET
from urllib.error import HTTPError
from urllib.request import Request, urlopen


def request(path, accept, status=200):
    req = Request(sys.argv[1].rstrip("/") + path, headers={"Accept": accept})
    try:
        response = urlopen(req, timeout=60)
    except HTTPError as error:
        response = error
    with response:
        body = response.read()
        assert response.status == status, (path, response.status, body)
        return response.headers, body


headers, home = request("/", "text/html")
assert headers.get_content_type() == "text/html" and b"<form" in home
ns = "{urn:shipping}"
for endpoint in ("shipment", "weight"):
    path = "/api/" + endpoint + "?grams=1250"
    headers, body = request(path, "application/json")
    assert headers.get_content_type() == "application/json"
    payload = json.loads(body)
    weight = payload["Weight"] if endpoint == "shipment" else payload
    assert weight == {"value": 1.25, "unit": "kg"}, payload

    headers, body = request(path, "application/xml")
    assert headers.get_content_type() == "application/xml"
    assert "accept" in {v.strip().lower() for v in headers["Vary"].split(",")}
    element = ET.fromstring(body)
    if endpoint == "shipment":
        assert element.tag == ns + "shipment"
        element = element.find(ns + "weight")
    else:
        assert element.tag == "mass"
    assert element is not None and element.attrib == {"unit": "kg"} and element.text == "1.25"
    request(path, "image/png", 406)
    request("/api/" + endpoint + "?grams=0", "application/json", 400)
    print(endpoint, "JSON, XML, 406 and invalid weight passed", flush=True)
