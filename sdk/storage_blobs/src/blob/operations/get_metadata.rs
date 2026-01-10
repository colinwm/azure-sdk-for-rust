use crate::prelude::*;
use azure_core::{headers::*, prelude::*, Method, RequestId};
use time::OffsetDateTime;

operation! {
    GetMetadata,
    client: BlobClient,
    ?if_modified_since: IfModifiedSinceCondition,
    ?if_match: IfMatchCondition,
    ?if_tags: IfTags,
    ?blob_versioning: BlobVersioning,
    ?lease_id: LeaseId
}

impl GetMetadataBuilder {
    pub fn into_future(mut self) -> GetMetadata {
        Box::pin(async move {
            let mut url = self.client.url()?;

            url.query_pairs_mut().append_pair("comp", "metadata");
            self.blob_versioning.append_to_url_query(&mut url);

            let mut headers = Headers::new();
            headers.add(self.lease_id);
            headers.add(self.if_modified_since);
            headers.add(self.if_match);
            headers.add(self.if_tags);

            let mut request = BlobClient::finalize_request(url, Method::Get, headers, None)?;

            let response = self.client.send(&mut self.context, &mut request).await?;

            response.headers().try_into()
        })
    }
}

#[derive(Debug, Clone)]
pub struct GetMetadataResponse {
    pub request_id: RequestId,
    pub etag: String,
    pub server: Option<String>,
    pub date: OffsetDateTime,
    pub metadata: Metadata,
}

impl TryFrom<&Headers> for GetMetadataResponse {
    type Error = azure_core::Error;

    fn try_from(headers: &Headers) -> Result<Self, Self::Error> {
        let server = match server_from_headers(headers) {
            Ok(s) => Some(s),
            Err(_) => {
                let mut header_dump = String::from("server header not found! All response headers:\n");
                for (name, value) in headers.iter() {
                    header_dump.push_str(&format!("  {}: {}\n", name.as_str(), value.as_str()));
                }
                panic!("{}", header_dump);
            }
        };
        Ok(GetMetadataResponse {
            request_id: request_id_from_headers(headers)?,
            etag: etag_from_headers(headers)?,
            server,
            date: date_from_headers(headers)?,
            metadata: headers.into(),
        })
    }
}
