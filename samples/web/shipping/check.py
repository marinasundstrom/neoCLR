"""Submit real browser forms against a running ShippingQuotes instance and the sample rates."""
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

url = sys.argv[1].rstrip("/")
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
    for language, country, heading, button, price in [
        ("en-US", "SE", "Parcel quote", "Calculate quote", "SEK 120.00"),
        ("sv-SE", "SE", "Fraktpris", "Beräkna pris", "120,00 SEK"),
        ("en-US", "US", "Parcel quote", "Calculate quote", "USD 15.00"),
        ("sv-SE", "FR", "Fraktpris", "Beräkna pris", "13,00 EUR"),
    ]:
        context = browser.new_context(locale=language, java_script_enabled=False,
                                      extra_http_headers={"Accept-Language": language},
                                      viewport={"width": 390, "height": 844})
        page = context.new_page()
        page.goto(url)
        assert page.get_by_role("heading", name=heading, exact=True).is_visible()
        assert page.locator("html").get_attribute("lang") == language[:2]
        assert page.locator("button").evaluate("(e) => getComputedStyle(e).backgroundColor") == "rgb(33, 86, 78)"
        page.locator("#country").select_option(country)
        page.locator("#weight").fill("2.5")
        with page.expect_navigation() as navigation:
            page.get_by_role("button", name=button).click()
        response = navigation.value
        assert response.status == 200 and response.request.method == "POST"
        assert response.request.post_data == f"country={country}&weight=2.5"
        assert page.locator(".result strong").inner_text().replace("\u00a0", " ") == price
        assert page.locator("#country").input_value() == country
        assert page.locator("#weight").input_value() == "2.5"
        print(language, price, flush=True)
        if os.getenv("QUOTE_SCREENSHOTS"):
            page.screenshot(path=str(Path(os.environ["QUOTE_SCREENSHOTS"]) / (language + ".png")))
        context.close()
    for payload, content_type, status, message in [
        ("country=%53%45&weight=2%2E5", "application/x-www-form-urlencoded", 200, "120,00 SEK"),
        ("country=XX&weight=1", "application/x-www-form-urlencoded", 404, "den här destinationen"),
        ("country=SE&weight=0", "application/x-www-form-urlencoded", 400, "Ange en vikt"),
        ("country=SE&weight=1&weight=2", "application/x-www-form-urlencoded", 400, "ett destinationsland"),
        ("country=SE&weight=%ZZ", "application/x-www-form-urlencoded", 400, "ett destinationsland"),
        ("{}", "application/json", 415, "Skicka paketformuläret"),
    ]:
        request = playwright.request.new_context()
        response = request.post(url + "/quote", data=payload,
                                headers={"Content-Type": content_type, "Accept-Language": "sv-SE"})
        assert (response.status, message in response.text().replace("\u00a0", " ")) == (status, True), (payload, response.status, response.text())
        request.dispose()
    request = playwright.request.new_context(extra_http_headers={"Accept-Language": "sv-SE"})
    response = request.post(url + "/quote", multipart={"country": "SE", "weight": "2.5"})
    assert response.status == 200 and "120,00 SEK" in response.text().replace("\u00a0", " ")
    response = request.post(url + "/quote", multipart={
        "country": "SE", "weight": "2.5",
        "label": {"name": "label.bin", "mimeType": "application/octet-stream", "buffer": b"\xff\x00"},
    })
    assert response.status == 400 and "ett destinationsland" in response.text()
    request.dispose()
    browser.close()
