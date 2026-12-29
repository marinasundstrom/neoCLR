"""Exercise the sample's cookie login against a separately running instance."""
import os
import sys
from playwright.sync_api import sync_playwright

base = sys.argv[1].rstrip("/")
with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
    session = browser.new_context(java_script_enabled=False)
    page = session.new_page()
    assert page.goto(base + "/account").status == 401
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
    assert visitor.new_page().goto(base + "/account").status == 401
    assert page.goto(base + "/account/account.html").status == 404
    page.goto(base + "/account")
    page.get_by_role("button", name="Sign out").click()
    page.wait_for_url(base + "/login")
    assert page.goto(base + "/account").status == 401
    visitor.add_cookies([cookie])
    assert visitor.pages[0].goto(base + "/account").status == 401
    print("PASS form sign-in, session cookie, private page, client isolation and sign-out")
    browser.close()
