use std::cell::RefCell;

use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::header::HeaderMap;
use rust_slim::fixture;

/// State shared by every `utils.Http` instance, like the static fields of the
/// Java fixture: a base URL set in one table is used by the next table.
#[derive(Default)]
struct Shared {
    service_url: String,
    token: String,
    headers: Vec<(String, String)>,
    verify_certificates: bool,
}

thread_local! {
    static SHARED: RefCell<Shared> = RefCell::new(Shared::default());
}

fn shared<T>(f: impl FnOnce(&mut Shared) -> T) -> T {
    SHARED.with(|shared| f(&mut shared.borrow_mut()))
}

/// Slim fixture `utils.Http`: REST calls over HTTP/HTTPS.
#[derive(Default)]
pub struct Http {
    status_code: i64,
    form_parameters: Vec<(String, String)>,
    response_headers: HeaderMap,
}

#[fixture("utils.Http")]
impl Http {
    pub fn set_base_url(&self, base_url: String) {
        shared(|s| s.service_url = base_url);
    }

    /// Appends `url` to the current service URL (or sets it when empty).
    pub fn set_service_url(&self, url: String) {
        let joined = shared(|s| {
            s.service_url = join_url(&s.service_url, &url);
            s.service_url.clone()
        });
        tracing::info!("Setting service URL: {joined}");
    }

    pub fn get_status_code(&self) -> i64 {
        self.status_code
    }

    /// Header sent with every following request, in every table.
    pub fn add_header(&self, header_name: String, header_value: String) {
        shared(|s| s.headers.push((header_name, header_value)));
    }

    /// Removes the headers added with `addHeader` and the authorization token.
    pub fn clear_headers(&self) {
        shared(|s| {
            s.headers.clear();
            s.token.clear();
        });
    }

    /// Sent as the `Authorization` header with every following request.
    pub fn set_authorization_token(&self, authorization_token: String) {
        shared(|s| s.token = authorization_token);
    }

    /// When true, `getResponse` and `getRequestForHttps` check TLS
    /// certificates. Off by default, like the Java fixture.
    pub fn set_verify_certificates(&self, verify: bool) {
        shared(|s| s.verify_certificates = verify);
    }

    pub fn add_form_parameter(&mut self, name: String, value: String) {
        self.form_parameters.push((name, value));
    }

    /// Value of the response header called `name`. When no header has that
    /// name, the first header whose value contains `name` (Java behaviour).
    pub fn get_header(&self, name: String) -> String {
        for (header, value) in &self.response_headers {
            tracing::info!(
                "Header Name:{header} Header value: {}",
                value.to_str().unwrap_or("")
            );
        }
        if let Some(value) = self.response_headers.get(name.as_str()) {
            return value.to_str().unwrap_or("").to_string();
        }
        self.response_headers
            .values()
            .filter_map(|value| value.to_str().ok())
            .find(|value| value.contains(&name))
            .unwrap_or("")
            .to_string()
    }

    /// GET `url` and return the body. Fails on a 4xx/5xx status.
    pub fn get_request(&mut self, url: String) -> Result<String, String> {
        let response = Client::new()
            .get(&url)
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .map_err(|e| e.to_string())?;
        tracing::info!("Sending 'GET' request to URL : {url}");
        tracing::info!("Response Code : {}", response.status().as_u16());
        if response.status().is_client_error() || response.status().is_server_error() {
            return Err(format!(
                "Server returned HTTP response code: {} for URL: {url}",
                response.status().as_u16()
            ));
        }
        self.read(response)
    }

    /// DELETE the service URL with a JSON body.
    pub fn delete_request_with_body(
        &mut self,
        input_json_string: String,
    ) -> Result<String, String> {
        let url = shared(|s| s.service_url.clone());
        tracing::info!("Getting service path:{url}");
        let request = with_shared_headers(Client::new().delete(&url))
            .header("Content-Type", "application/json")
            .body(input_json_string);
        self.execute(request)
    }

    /// GET the service URL without checking the TLS certificate.
    pub fn get_request_for_https(&mut self) -> Result<String, String> {
        let url = shared(|s| s.service_url.clone());
        tracing::info!("Getting service path:{url}");
        let request = with_shared_headers(client()?.get(&url));
        self.execute(request)
    }

    /// `request_type` is get, post, put or delete. A post sends the form
    /// parameters when any were added, otherwise `input_string` as the body.
    pub fn get_response(
        &mut self,
        media_type: String,
        request_type: String,
        input_string: String,
    ) -> Result<String, String> {
        let url = shared(|s| s.service_url.clone());
        let client = client()?;
        let request = match request_type.to_lowercase().as_str() {
            "get" => client.get(&url).header("Content-Type", &media_type),
            "delete" => client.delete(&url).header("Content-Type", &media_type),
            "put" => {
                let request = client.put(&url).header("Content-Type", &media_type);
                if input_string.is_empty() {
                    request
                } else {
                    request.body(input_string)
                }
            }
            "post" if !self.form_parameters.is_empty() => {
                client.post(&url).form(&self.form_parameters)
            }
            "post" => client
                .post(&url)
                .header("Content-Type", &media_type)
                .body(input_string),
            other => return Err(format!("Unsupported request type: {other}")),
        };
        self.execute(with_shared_headers(request))
    }
}

impl Http {
    fn execute(&mut self, request: RequestBuilder) -> Result<String, String> {
        let response = request.send().map_err(|e| e.to_string())?;
        self.read(response)
    }

    fn read(&mut self, response: Response) -> Result<String, String> {
        self.status_code = i64::from(response.status().as_u16());
        self.response_headers = response.headers().clone();
        let body = response.text().map_err(|e| e.to_string())?;
        let result = join_lines(&body);
        tracing::info!("Status code for response is - {}", self.status_code);
        tracing::info!("Returning result -  {result}");
        Ok(result)
    }
}

fn client() -> Result<Client, String> {
    let verify = shared(|s| s.verify_certificates);
    Client::builder()
        .danger_accept_invalid_certs(!verify)
        .build()
        .map_err(|e| e.to_string())
}

fn with_shared_headers(mut request: RequestBuilder) -> RequestBuilder {
    let (token, headers) = shared(|s| (s.token.clone(), s.headers.clone()));
    if !token.is_empty() {
        request = request.header("Authorization", token);
    }
    for (name, value) in headers {
        request = request.header(name, value);
    }
    request
}

fn join_url(base: &str, url: &str) -> String {
    if base.is_empty() {
        url.to_string()
    } else if base.ends_with('/') && url.starts_with('/') {
        format!("{base}{}", &url[1..])
    } else if base.ends_with('/') || url.starts_with('/') {
        format!("{base}{url}")
    } else {
        format!("{base}/{url}")
    }
}

/// The Java fixture read bodies line by line and joined them without line
/// breaks; checks written against it expect the same single-line text.
fn join_lines(body: &str) -> String {
    body.lines().collect()
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    use super::*;

    /// Serves one request and sends the raw request text back to the test.
    fn serve_once(status: &str, body: &str) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nX-Request-Id: abc-123\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream);
            let mut request = String::new();
            let mut content_length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                    content_length = value.trim().parse().unwrap();
                }
                request.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; content_length];
            reader.read_exact(&mut body).unwrap();
            request.push_str(&String::from_utf8_lossy(&body));
            reader.get_mut().write_all(response.as_bytes()).unwrap();
            tx.send(request).unwrap();
        });
        (url, rx)
    }

    #[test]
    fn post_sends_body_headers_and_token() {
        let (url, request) = serve_once("201 Created", "{\n  \"id\": 101\n}");
        let mut http = Http::default();
        http.set_base_url(format!("{url}/posts"));
        http.clear_headers();
        http.add_header("X-Test".into(), "yes".into());
        http.set_authorization_token("Bearer t".into());
        let body = http
            .get_response("application/json".into(), "post".into(), "{\"a\":1}".into())
            .unwrap();
        http.clear_headers();
        assert_eq!(body, "{  \"id\": 101}");
        assert_eq!(http.get_status_code(), 201);
        assert_eq!(http.get_header("x-request-id".into()), "abc-123");
        assert_eq!(http.get_header("123".into()), "abc-123");
        let request = request.recv().unwrap().to_lowercase();
        assert!(request.starts_with("post /posts "));
        assert!(request.contains("x-test: yes"));
        assert!(request.contains("authorization: bearer t"));
        assert!(request.ends_with("{\"a\":1}"));
    }

    #[test]
    fn form_parameters_and_get_request_errors() {
        let (url, request) = serve_once("200 OK", "ok");
        let mut http = Http::default();
        http.set_base_url(url);
        http.add_form_parameter("name".into(), "a b".into());
        http.get_response("text/plain".into(), "post".into(), String::new())
            .unwrap();
        assert!(request.recv().unwrap().ends_with("name=a+b"));

        let (url, _request) = serve_once("404 Not Found", "missing");
        assert!(Http::default().get_request(url).is_err());
    }

    #[test]
    fn service_url_joins_with_one_slash() {
        assert_eq!(join_url("", "http://h/a"), "http://h/a");
        assert_eq!(join_url("http://h/a", "b"), "http://h/a/b");
        assert_eq!(join_url("http://h/a/", "/b"), "http://h/a/b");
        assert_eq!(join_url("http://h/a", "/b"), "http://h/a/b");
        assert_eq!(join_lines("a\r\nb\nc"), "abc");
    }
}
