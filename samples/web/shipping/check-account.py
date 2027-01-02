"""Exercise the sample's cookie login against a separately running instance."""
import os
import sys
from playwright.sync_api import sync_playwright

base = sys.argv[1].rstrip("/")
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
    session = browser.new_context(java_script_enabled=False)
    page = session.new_page()
    assert page.request.get(base + "/account").status == 401
    page.goto(base)
    page.get_by_role("link", name="Sign in").click()
    assert page.get_by_role("heading", name="Customer sign-in").is_visible()
    page.get_by_label("Username").fill("customer")
    page.get_by_label("Password").fill("wrong")
    with page.expect_navigation() as denied:
        page.get_by_role("button", name="Sign in").click()
    assert denied.value.status == 401
    assert page.get_by_role("alert").is_visible()
    assert not session.cookies()
    page.goto(base + "/login")
    page.get_by_label("Username").fill("customer")
    page.get_by_label("Password").fill(os.environ["SHIPPING_DEMO_PASSWORD"])
    page.get_by_role("button", name="Sign in").click()
    page.wait_for_url(base + "/account")
    assert page.get_by_role("heading", name="Shipping account").is_visible()
    assert page.reload().status == 200
    cookie, = session.cookies()
    assert cookie["name"] == "northline-session" and cookie["httpOnly"] and cookie["secure"]
    visitor = browser.new_context(java_script_enabled=False)
    shopper = visitor.new_page()
    assert shopper.request.get(base + "/account").status == 401
    if "--register" in sys.argv[2:]:
        # A fresh browser starts with a public quote and keeps the parcel through login.
        shopper = visitor.pages[0]
        shopper.goto(base)
        shopper.get_by_label("Destination country").select_option("SE")
        shopper.locator("#weight").fill("2.5")
        shopper.get_by_role("button", name="Calculate quote").click()
        assert "120.00" in shopper.locator(".result strong").inner_text()
        shopper.get_by_role("link", name="Register this shipment").click()
        shopper.get_by_label("Username").fill("customer")
        shopper.get_by_label("Password").fill(os.environ["SHIPPING_DEMO_PASSWORD"])
        shopper.get_by_role("button", name="Sign in").click()
        shopper.wait_for_url(base + "/account/SE/2500")
        count_before = shopper.locator("main ol li").count()
        key = shopper.locator("input[name=key]").input_value()
        shopper.get_by_role("button", name="Register shipment").click()
        shopper.wait_for_url(base + "/account")
        assert "SE · 2500 g" in shopper.locator("main ol li").first.inner_text()
        assert shopper.locator("main ol li").count() == count_before + 1
        replay = visitor.request.post(base + "/account/shipments",
                                      form={"country": "SE", "grams": "2500", "key": key},
                                      max_redirects=0)
        assert replay.status == 303
        shopper.reload()
        assert shopper.locator("main ol li").count() == count_before + 1
        # The second sign-in rotated the demo account's single active session.
        assert page.request.get(base + "/account").status == 401
        session, visitor = visitor, session
        page = shopper
        cookie, = session.cookies()
        visitor.clear_cookies()
    assert page.request.get(base + "/assets/account/account.html").status == 404
    assert page.request.get(base + "/account/account.html").status == 404
    page.goto(base + "/account")
    page.get_by_role("button", name="Sign out").click()
    page.wait_for_url(base + "/login")
    assert page.request.get(base + "/account").status == 401
    visitor.add_cookies([cookie])
    assert visitor.request.get(base + "/account").status == 401
    for language, title, invalid, account_title, register, history in [
        ("he-IL", "כניסת לקוחות", "שגויים", "חשבון המשלוחים", "רישום משלוח", "משלוחים אחרונים"),
        ("sv-SE", "Kundinloggning", "Fel användarnamn", "Fraktkonto", "Registrera försändelsen", "Senaste försändelser"),
        ("es-MX", "Acceso de clientes", "son incorrectos", "Cuenta de envíos", "Registrar envío", "Envíos recientes"),
    ]:
        localized = browser.new_context(java_script_enabled=False, extra_http_headers={"Accept-Language": language})
        login = localized.new_page()
        assert login.goto(base + "/login/SE/2500").status == 200
        assert login.locator("html").get_attribute("lang") == language[:2]
        direction = "rtl" if language == "he-IL" else "ltr"
        assert login.locator("body").evaluate("(body) => getComputedStyle(body).direction") == direction
        assert login.get_by_role("heading", name=title).is_visible()
        login.locator("#username").fill("customer")
        login.locator("#password").fill("wrong")
        with login.expect_navigation() as denied:
            login.locator("button").click()
        assert denied.value.status == 401 and invalid in login.get_by_role("alert").inner_text()
        login.locator("#username").fill("customer")
        login.locator("#password").fill(os.environ["SHIPPING_DEMO_PASSWORD"])
        login.locator("button").click()
        login.wait_for_url(base + "/account/SE/2500")
        assert login.get_by_role("heading", name=account_title).is_visible()
        assert login.get_by_role("heading", name=history).is_visible()
        assert login.get_by_role("button", name=register).is_visible()
        localized.close()
    print("PASS form sign-in, session cookie, private page, client isolation and sign-out")
    browser.close()
