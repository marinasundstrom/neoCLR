"""Submit real browser forms against a running ShippingQuotes instance and the sample rates."""
from decimal import Decimal
import re
import os
import sys
from pathlib import Path
from playwright.sync_api import sync_playwright

url = sys.argv[1].rstrip("/")
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
    language, country, heading, button, price = "sv-SE", "SE", "Fraktpris", "Beräkna pris", "120,00 SEK"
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
    assert page.locator("#priceUnit option").evaluate_all("(options) => options.map(o => o.value)") == ["kg", "lb"]
    page.locator("#priceUnit").select_option("lb")
    with page.expect_navigation() as navigation:
        page.get_by_role("button", name=button).click()
    response = navigation.value
    assert response.status == 200 and response.request.method == "POST"
    assert response.request.post_data == f"country={country}&weight=2.5&priceUnit=lb"
    assert page.locator(".result strong").inner_text().replace("\u00a0", " ") == price
    assert page.locator("#country").input_value() == country
    assert page.locator("#weight").input_value() == "2.5"
    assert page.locator("#priceUnit").input_value() == "lb"
    detail = page.locator(".result p").first.inner_text().replace("\u00a0", " ")
    rate = re.search(r"(\d+,\d+) SEK/lb", detail)
    assert rate and Decimal(rate[1].replace(",", ".")) == Decimal("21.77243376"), detail
    print(language, price, flush=True)
    if os.getenv("QUOTE_SCREENSHOTS"):
        page.screenshot(path=str(Path(os.environ["QUOTE_SCREENSHOTS"]) / (language + ".png")))
    context.close()
    browser.close()
