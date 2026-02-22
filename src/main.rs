use headless_chrome::protocol::cdp::{Emulation, Page};
use headless_chrome::{Browser, LaunchOptions};
use std::error::Error;
use std::io::Write;
use std::sync::{Arc, Mutex};

const ORAR_LINK: &str = "https://drive.google.com/file/d/1Ng3l9nsmA_VaaijtbPusV9yy0xIRLEO0/preview";

fn get_orar(page_number: usize) -> Result<(), Box<dyn Error>> {
    let opts = LaunchOptions::default_builder()
        .window_size(Some((1920, 1080)))
        .headless(true)
        .build()?;
    let browser = Browser::new(opts)?;
    let tab = browser.new_tab()?;
    let _ = tab.call_method(Emulation::SetDeviceMetricsOverride {
        width: 1920,
        height: 1080,
        device_scale_factor: 2.0,
        mobile: false,
        scale: None,
        device_posture: None,
        screen_width: None,
        screen_height: None,
        position_x: None,
        position_y: None,
        dont_set_visible_size: None,
        screen_orientation: None,
        viewport: None,
        display_feature: None,
    });
    tab.navigate_to(ORAR_LINK)?;
    let page_number_input = tab.wait_for_element("[inputmode=\"numeric\"]")?;
    page_number_input.click()?;
    tab.press_key("ArrowRight")?
        .press_key("Backspace")?
        .type_str(page_number.to_string().as_str())?
        .press_key("Enter")?;

    tab.evaluate(
        "document.querySelector('[inputmode=\"numeric\"]').parentElement.parentElement.parentElement.remove();",
        true,
    )?;
    let image_element = tab.wait_for_element(
        format!(
            "img[alt=\"Pagina {0} din 101\"], img[alt=\"Page {0} of 101\"]",
            page_number
        )
        .as_str(),
    )?;
    let mut img_file = std::fs::File::create("orar.png")?;
    let data = image_element.capture_screenshot(Page::CaptureScreenshotFormatOption::Png)?;
    img_file.write_all(&data)?;
    Ok(())
}

fn main() {
    get_orar(19).unwrap();
}
