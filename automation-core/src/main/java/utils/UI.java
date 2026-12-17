package utils;

import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

import com.microsoft.playwright.Browser;
import com.microsoft.playwright.BrowserContext;
import com.microsoft.playwright.BrowserType;
import com.microsoft.playwright.Dialog;
import com.microsoft.playwright.Locator;
import com.microsoft.playwright.Page;
import com.microsoft.playwright.Playwright;
import com.microsoft.playwright.options.LoadState;
import com.microsoft.playwright.options.SelectOption;
import com.microsoft.playwright.options.WaitForSelectorState;


/**
 * Playwright based UI helper exposed to FitNesse (Slim) as <code>utils.UI</code>.
 * The method names and the (identifier, findBy) arguments are the same as the
 * old Selenium implementation; the "driver" argument is now a Playwright
 * {@link Page}.
 */
public class UI {

	private static final double TIMEOUT_MS = 12000;
	private static String url = "";
	private static Playwright playwright = null;
	private static Locator table = null;
	private static Dialog lastDialog = null;

	public static void setBaseUrl(String baseUrl) {
		url = baseUrl;
	}

	/**
	 * Starts a browser and returns a new page.
	 * 
	 * @param browser
	 *            chrome, chromehd (headless chrome), firefox, safari (webkit),
	 *            edge. Anything else starts chromium.
	 * @param locale
	 *            browser locale, e.g. en-US
	 */
	public static Page initialize(String browser, String locale) {
		String name = browser.toLowerCase();
		// Chrome / Edge are launched from the locally installed browser, so there is
		// no need to let Playwright download its own browsers on startup.
		boolean installedBrowser = name.equals("chrome") || name.equals("chromehd") || name.equals("edge");
		Playwright.CreateOptions createOptions = new Playwright.CreateOptions();
		if (installedBrowser) {
			createOptions.setEnv(java.util.Collections.singletonMap("PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD", "1"));
		}
		playwright = Playwright.create(createOptions);
		boolean headless = name.equals("chromehd") || "true".equals(System.getProperty("headless"));
		BrowserType.LaunchOptions options = new BrowserType.LaunchOptions().setHeadless(headless);

		BrowserType type;
		switch (name) {
		case "firefox":
			type = playwright.firefox();
			break;
		case "safari":
		case "webkit":
			type = playwright.webkit();
			break;
		case "edge":
			type = playwright.chromium();
			options.setChannel("msedge");
			break;
		case "chrome":
		case "chromehd":
			type = playwright.chromium();
			options.setChannel("chrome");
			break;
		default:
			type = playwright.chromium();
			break;
		}
		Log.info("Initializing browser " + browser);
		Browser b = type.launch(options);
		Browser.NewContextOptions contextOptions = new Browser.NewContextOptions().setViewportSize(1600, 900);
		if (locale != null && !locale.isEmpty()) {
			contextOptions.setLocale(locale);
		}
		BrowserContext context = b.newContext(contextOptions);
		context.setDefaultTimeout(TIMEOUT_MS);
		Page page = context.newPage();
		page.onDialog(d -> lastDialog = d);
		return page;
	}

	public static void launchBrowser(String pageUrl, Page driver) {
		if (url.isEmpty() || pageUrl.contains("http")) {
			url = pageUrl;
		} else if (!url.endsWith("/") && !pageUrl.startsWith("/")) {
			url = url + "/" + pageUrl;
		} else {
			url = url + pageUrl;
		}
		Log.info("Setting URL: " + url);
		driver.navigate(url);
	}

	public static void closeBrowser(Page driver) {
		try {
			Browser b = driver.context().browser();
			driver.context().close();
			if (b != null) {
				b.close();
			}
			if (playwright != null) {
				playwright.close();
				playwright = null;
			}
			Log.info("Closing browser.");
		} catch (Exception e) {
			Log.error("Error in closing browser: " + e.getMessage());
		}
	}

	public static void clearDriver(Page driver) {
		closeBrowser(driver);
	}

	// ---------------------------------------------------------------- locators

	/** Attribute names in CSS selectors (whitelist avoids injection via the name side). */
	private static String requireSafeCssAttributeName(String name) {
		if (name == null || !name.matches("[a-zA-Z][a-zA-Z0-9_:-]*")) {
			throw new IllegalArgumentException("Invalid attribute name: " + name);
		}
		return name;
	}

	/** Escape a value for use inside a double-quoted CSS attribute selector. */
	private static String cssQuotedAttributeValue(String value) {
		if (value == null) {
			return "";
		}
		StringBuilder sb = new StringBuilder(value.length() + 8);
		for (int i = 0; i < value.length(); i++) {
			char c = value.charAt(i);
			switch (c) {
			case '\\':
				sb.append("\\\\");
				break;
			case '"':
				sb.append("\\\"");
				break;
			case '\n':
				sb.append("\\A ");
				break;
			case '\r':
				break;
			default:
				if (c < 0x20) {
					sb.append(String.format("\\%06X ", (int) c));
				} else {
					sb.append(c);
				}
			}
		}
		return sb.toString();
	}

	/** Escape text for Playwright :text-is("...") selectors. */
	private static String playwrightQuotedText(String text) {
		if (text == null) {
			return "";
		}
		return text.replace("\\", "\\\\").replace("\"", "\\\"");
	}

	private static String selector(String identifier, String findBy) {
		if (identifier == null) {
			identifier = "";
		}
		switch (findBy.toLowerCase()) {
		case "id":
			return "[id=\"" + cssQuotedAttributeValue(identifier) + "\"]";
		case "name":
			return "[name=\"" + cssQuotedAttributeValue(identifier) + "\"]";
		case "xpath":
			return "xpath=" + identifier;
		case "linktext":
			return "a:text-is(\"" + playwrightQuotedText(identifier) + "\")";
		case "cssselector":
		case "css":
		case "tagname":
			return identifier;
		case "classname":
			return "[class~=\"" + cssQuotedAttributeValue(identifier) + "\"]";
		default:
			throw new IllegalArgumentException("Unsupported findBy: " + findBy);
		}
	}

	private static Locator locator(String identifier, String findBy, Page driver) {
		Log.info("Finding element " + identifier + " by " + findBy);
		return driver.locator(selector(identifier, findBy));
	}

	private static Locator first(String identifier, String findBy, Page driver) {
		return locator(identifier, findBy, driver).first();
	}

	// ----------------------------------------------------------------- actions

	public void click(String elementIdentifier, String findBy, Page driver) {
		first(elementIdentifier, findBy, driver).click();
	}

	public void clickAll(String elementIdentifier, String findBy, Page driver) {
		Locator all = locator(elementIdentifier, findBy, driver);
		for (int i = 0; i < all.count(); i++) {
			all.nth(i).click();
		}
	}

	public void clickByIndex(String elementIdentifier, String findBy, int index, Page driver) {
		locator(elementIdentifier, findBy, driver).nth(index).click();
	}

	public void mouseHover(String elementIdentifier, String findBy, Page driver) {
		first(elementIdentifier, findBy, driver).hover();
	}

	public void mouseClick(String elementIdentifier, String findBy, Page driver) {
		Locator element = first(elementIdentifier, findBy, driver);
		element.hover();
		element.click();
	}

	public void sendKeys(String elementIdentifier, String findBy, String text, Page driver) {
		first(elementIdentifier, findBy, driver).fill(text);
	}

	public void sendKeys(String elementIdentifier, String findBy, int position, String text, Page driver) {
		locator(elementIdentifier, findBy, driver).nth(position).fill(text);
	}

	/**
	 * Presses a key combination on the element, e.g. Control+A, Enter, Tab.
	 */
	public void sendControlKey(String elementIdentifier, String findBy, String key, Page driver) {
		first(elementIdentifier, findBy, driver).press(key);
	}

	public void pressKey(String key, Page driver) {
		driver.keyboard().press(key);
	}

	public void clearValue(String elementIdentifier, String findBy, Page driver) {
		first(elementIdentifier, findBy, driver).clear();
	}

	public boolean selectDropdownValue(String elementIdentifier, String findBy, String value, Page driver) {
		Locator select = first(elementIdentifier, findBy, driver);
		try {
			select.selectOption(new SelectOption().setLabel(value));
			return true;
		} catch (Exception e) {
			Log.error("Could not select " + value + ": " + e.getMessage());
			return false;
		}
	}

	public boolean selectDropdownValueByIndex(String elementIdentifier, String findBy, int index, Page driver) {
		try {
			first(elementIdentifier, findBy, driver).selectOption(new SelectOption().setIndex(index));
			return true;
		} catch (Exception e) {
			Log.error("Could not select index " + index + ": " + e.getMessage());
			return false;
		}
	}

	// -------------------------------------------------------------------- read

	public String getText(String elementIdentifier, String findBy, Page driver) {
		return first(elementIdentifier, findBy, driver).innerText();
	}

	public String getValue(String elementIdentifier, String findBy, Page driver) {
		return first(elementIdentifier, findBy, driver).inputValue();
	}

	public String getValues(String elementIdentifier, String findBy, Page driver) {
		return String.join(",", locator(elementIdentifier, findBy, driver).allInnerTexts());
	}

	public int getCountOfElements(String elementIdentifier, String findBy, Page driver) {
		return locator(elementIdentifier, findBy, driver).count();
	}

	public String getElementAttribute(String elementIdentifier, String findBy, String attribute, Page driver) {
		return first(elementIdentifier, findBy, driver).getAttribute(attribute);
	}

	public String innerHtmlCode(String findBy, String element, Page driver) {
		return first(element, findBy, driver).innerHTML();
	}

	public String getListContentsByIdentifier(String elementIdentifier, String findBy, String separator, Page driver) {
		return String.join(separator, locator(elementIdentifier, findBy, driver).allInnerTexts());
	}

	public String getPageTitle(Page driver) {
		return driver.title();
	}

	public String getWindowTitle(Page driver) {
		return driver.title();
	}

	public String currentUrl(Page driver) {
		return driver.url();
	}

	public boolean isElementPresent(String elementIdentifier, String findBy, Page driver) {
		return locator(elementIdentifier, findBy, driver).count() > 0;
	}

	public String isElementDisplayed(String elementIdentifier, String findBy, Page driver) {
		return String.valueOf(first(elementIdentifier, findBy, driver).isVisible());
	}

	public String isElementEnabled(String elementIdentifier, String findBy, Page driver) {
		return String.valueOf(first(elementIdentifier, findBy, driver).isEnabled());
	}

	public String isElementSelected(String elementIdentifier, String findBy, Page driver) {
		return String.valueOf(first(elementIdentifier, findBy, driver).isChecked());
	}

	// ---------------------------------------------------------------- dialogs

	public boolean isAlertPresent(Page driver) {
		return lastDialog != null;
	}

	public String getPopupMessage(Page driver) {
		return lastDialog == null ? "" : lastDialog.message();
	}

	public void acceptAlert(Page driver) {
		if (lastDialog != null) {
			lastDialog.accept();
			lastDialog = null;
		}
	}

	public void promptAlert(String text, Page driver) {
		if (lastDialog != null) {
			lastDialog.accept(text);
			lastDialog = null;
		}
	}

	public void dismissAlert(Page driver) {
		if (lastDialog != null) {
			lastDialog.dismiss();
			lastDialog = null;
		}
	}

	// ------------------------------------------------------------- navigation

	public static void wait(int seconds) {
		try {
			Thread.sleep(seconds * 1000L);
		} catch (InterruptedException e) {
			Thread.currentThread().interrupt();
		}
	}

	public void navigateBack(Page driver) {
		driver.goBack();
	}

	public void navigateForward(Page driver) {
		driver.goForward();
	}

	public void refresh(Page driver) {
		driver.reload();
	}

	public void navigateToUrl(String pageUrl, Page driver) {
		driver.navigate(pageUrl);
	}

	public void deleteAllCookies(Page driver) {
		driver.context().clearCookies();
	}

	public static void selectBrowserTab(String tabIndex, Page driver) {
		List<Page> pages = driver.context().pages();
		pages.get(Integer.parseInt(tabIndex)).bringToFront();
	}

	/**
	 * Playwright locators are frame aware through <code>frameLocator</code>;
	 * this simply checks the frame exists so that old pages keep working.
	 */
	public void switchToFrame(String elementIdentifier, String findBy, Page driver) {
		driver.waitForSelector(selector(elementIdentifier, findBy), new Page.WaitForSelectorOptions().setState(WaitForSelectorState.ATTACHED));
		Log.info("Frame " + elementIdentifier + " found. Playwright pierces frames through frameLocator.");
	}

	public void scrollDown(Page driver) {
		driver.evaluate("window.scrollTo(0, document.body.scrollHeight)");
	}

	public void scrollUp(Page driver) {
		driver.evaluate("window.scrollTo(0, 0)");
	}

	public void formSubmit(String action, Page driver) {
		driver.evaluate(
				"action => { for (const form of document.querySelectorAll('form')) { if (form.getAttribute('action') === action) { form.submit(); return; } } }",
				action);
	}

	public static void takeScreenshot(String fileName, Page driver) {
		Path path = Paths.get(fileName.endsWith(".png") ? fileName : fileName + ".png");
		driver.screenshot(new Page.ScreenshotOptions().setPath(path).setFullPage(true));
	}

	// ------------------------------------------------------------------ waits

	public void waitForElementToBeDisplayed(String elementIdentifier, String findBy, String timeOut, Page driver) {
		first(elementIdentifier, findBy, driver).waitFor(new Locator.WaitForOptions()
				.setState(WaitForSelectorState.VISIBLE).setTimeout(Integer.parseInt(timeOut) * 1000.0));
	}

	public void waitForElementToBeClickable(String elementIdentifier, String findBy, String timeOut, Page driver) {
		waitForElementToBeDisplayed(elementIdentifier, findBy, timeOut, driver);
	}

	public void waitForElementToBeEnabled(String elementIdentifier, String findBy, String timeOut, Page driver) {
		Locator element = first(elementIdentifier, findBy, driver);
		long end = System.currentTimeMillis() + Integer.parseInt(timeOut) * 1000L;
		while (!element.isEnabled() && System.currentTimeMillis() < end) {
			wait(1);
		}
	}

	public void waitForElementToDisappear(String elementIdentifier, String findBy, String timeOut, Page driver) {
		first(elementIdentifier, findBy, driver).waitFor(new Locator.WaitForOptions()
				.setState(WaitForSelectorState.HIDDEN).setTimeout(Integer.parseInt(timeOut) * 1000.0));
	}

	public String waitForTextToBePresentInElement(String elementIdentifier, String findBy, String text, String timeOut, Page driver) {
		Locator element = first(elementIdentifier, findBy, driver);
		long end = System.currentTimeMillis() + Integer.parseInt(timeOut) * 1000L;
		while (System.currentTimeMillis() < end) {
			if (element.innerText().contains(text)) {
				return "true";
			}
			wait(1);
		}
		return "false";
	}

	public void waitForPageLoad(Page driver) {
		driver.waitForLoadState(LoadState.LOAD);
	}

	// ----------------------------------------------------------------- tables

	/**
	 * Remembers the table with the given attribute for the table helpers below.
	 */
	public void getTable(String attributeName, String attributeValue, Page driver) {
		String attr = requireSafeCssAttributeName(attributeName);
		table = driver.locator(
				"table[" + attr + "=\"" + cssQuotedAttributeValue(attributeValue) + "\"]").first();
	}

	public String getTableRowCount() {
		return String.valueOf(table.locator("tr").count());
	}

	public int getTableColumnCountInRow(int rowIndex, Page driver) {
		return table.locator("tr").nth(rowIndex).locator("td,th").count();
	}

	public String getTableCellValue(String row, String col) {
		return table.locator("tr").nth(Integer.parseInt(row)).locator("td,th").nth(Integer.parseInt(col)).innerText();
	}

	public String getTableColumnValuesInRow(int rowIndex, String separator) {
		return String.join(separator, table.locator("tr").nth(rowIndex).locator("td,th").allInnerTexts());
	}

	public String getHeaderValues(String separator) {
		return String.join(separator, table.locator("th").allInnerTexts());
	}

	public String getTableContents(String separator) {
		List<String> rows = new ArrayList<>();
		Locator trs = table.locator("tr");
		for (int i = 0; i < trs.count(); i++) {
			rows.add(String.join(separator, trs.nth(i).locator("td,th").allInnerTexts()));
		}
		return String.join("\n", rows);
	}

	public String getTableColumnContents(String index, String separator) {
		List<String> values = new ArrayList<>();
		Locator trs = table.locator("tr");
		for (int i = 0; i < trs.count(); i++) {
			Locator cells = trs.nth(i).locator("td,th");
			if (cells.count() > Integer.parseInt(index)) {
				values.add(cells.nth(Integer.parseInt(index)).innerText());
			}
		}
		return String.join(separator, values);
	}

	public void clickElementInTableCell(String rowIndex, String columnIndex, String elementIdentifier, String findBy) {
		table.locator("tr").nth(Integer.parseInt(rowIndex)).locator("td,th").nth(Integer.parseInt(columnIndex))
				.locator(selector(elementIdentifier, findBy)).first().click();
	}

	public String getTableRowIndexByCellValue(String columnIndex, String value) {
		Locator trs = table.locator("tr");
		for (int i = 0; i < trs.count(); i++) {
			Locator cells = trs.nth(i).locator("td,th");
			if (cells.count() > Integer.parseInt(columnIndex)
					&& cells.nth(Integer.parseInt(columnIndex)).innerText().trim().equals(value)) {
				return String.valueOf(i);
			}
		}
		return "-1";
	}
}
