//! Reading points without a query.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn get_points(
        &self,
        request: Request<GetPointsRequest>,
    ) -> Result<Response<GetPointsResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default"
        } else {
            &req.collection
        }
        .to_string();

        if let Some(col) = self.manager.get(&user_id, &col_name).await {
            let ids: Vec<u32> = req.ids.clone();
            let points = col.get_points(&ids);
            let proto_points = points
                .into_iter()
                .map(|(id, vector, meta)| point_data(id, vector, &meta))
                .collect();
            Ok(Response::new(GetPointsResponse {
                points: proto_points,
            }))
        } else {
            Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )))
        }
    }

    pub(super) async fn scroll(
        &self,
        request: Request<ScrollRequest>,
    ) -> Result<Response<ScrollResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;
        let limit = if req.limit == 0 {
            100
        } else {
            req.limit as usize
        };
        let offset = req.offset as usize;

        if let Some(col) = self.manager.get(&owner, &col_name).await {
            let filters = parse_complex_filters(&req.filters);
            let points = col.scroll(limit, offset, &filters);
            let proto_points = points
                .into_iter()
                .map(|(id, vector, meta)| point_data(id, vector, &meta))
                .collect();
            Ok(Response::new(ScrollResponse {
                points: proto_points,
            }))
        } else {
            Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )))
        }
    }

    pub(super) async fn count(
        &self,
        request: Request<CountRequest>,
    ) -> Result<Response<CountResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;

        if let Some(col) = self.manager.get(&owner, &col_name).await {
            let filters = parse_complex_filters(&req.filters);
            let count = col.count_filtered(&filters) as u64;
            Ok(Response::new(CountResponse { count }))
        } else {
            Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )))
        }
    }
}
