use ruffle_core::backend::navigator::*;
use ruffle_core::{context::UpdateContext, external::{ExternalInterfaceProvider, Value}, loader::Error};
use ruffle_core::socket::*;
use std::{borrow::Cow, time::Duration};
use indexmap::IndexMap;
use url::{ParseError, Url};
pub const HOST: &str = "http://127.0.0.1:8765";
pub struct Nav { pub root: String, pub sp: NullSpawner }
struct R(String, Option<Vec<u8>>);
impl SuccessResponse for R {
    fn url(&self) -> Cow<'_, str> { Cow::Borrowed(&self.0) }
    fn set_url(&mut self, u: String) { self.0 = u }
    fn body(self: Box<Self>) -> OwnedFuture<Vec<u8>, Error> { Box::pin(async move { Ok(self.1.unwrap()) }) }
    fn text_encoding(&self) -> Option<&'static encoding_rs::Encoding> { None }
    fn status(&self) -> u16 { 200 }
    fn redirected(&self) -> bool { false }
    fn next_chunk(&mut self) -> OwnedFuture<Option<Vec<u8>>, Error> { let d = self.1.take(); Box::pin(async move { Ok(d) }) }
    fn expected_length(&self) -> Result<Option<u64>, Error> { Ok(self.1.as_ref().map(|d| d.len() as u64)) }
}
impl NavigatorBackend for Nav {
    fn navigate_to_url(&self, u: &str, _: &str, _: Option<(NavigationMethod, IndexMap<String, String>)>) { eprintln!("NAV {u}"); }
    fn fetch(&self, r: Request) -> OwnedFuture<Box<dyn SuccessResponse>, ErrorResponse> {
        let u = self.resolve_url(r.url()).unwrap();
        let p = format!("{}{}", self.root, u.path());
        let d = std::fs::read(&p).or_else(|_| std::fs::read(format!("{p}.json")));
        eprintln!("FETCH {u} {:?}", d.as_ref().map(|d| d.len()).ok());
        Box::pin(async move { match d {
            Ok(d) => Ok(Box::new(R(u.to_string(), Some(d))) as Box<dyn SuccessResponse>),
            Err(e) => Err(ErrorResponse { url: u.to_string(), error: Error::FetchError(e.to_string()) }),
        }})
    }
    fn resolve_url(&self, u: &str) -> Result<Url, ParseError> { Url::parse(&format!("{HOST}/assets/")).unwrap().join(u) }
    fn spawn_future(&mut self, f: OwnedFuture<(), Error>) { self.sp.spawn_local(f) }
    fn pre_process_url(&self, u: Url) -> Url { u }
    fn connect_socket(&mut self, _: String, _: u16, _: Duration, _: SocketHandle, _: async_channel::Receiver<Vec<u8>>, _: async_channel::Sender<SocketAction>) {}
}
pub struct Ext;
impl ExternalInterfaceProvider for Ext {
    fn call_method(&self, _: &mut UpdateContext<'_>, n: &str, a: &[Value]) -> Value { eprintln!("EXT {n} {}", format!("{a:?}").chars().take(300).collect::<String>()); Value::Null }
    fn on_callback_available(&self, n: &str) { eprintln!("EXTCB {n}"); }
    fn get_id(&self) -> Option<String> { Some("swf1234".into()) }
}
