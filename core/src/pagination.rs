use std::future::Future;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Deserialize, Serialize)]
pub struct Page<T> {
    pub end_cursor: Option<Uuid>,
    pub has_next_page: bool,
    pub nodes: Vec<T>,
}

impl<T> Default for Page<T> {
    fn default() -> Self {
        Self {
            end_cursor: None,
            has_next_page: false,
            nodes: Vec::new(),
        }
    }
}

impl<T> Page<T> {
    pub async fn new<CT, CF, RT, RF, QF, E>(
        params: &PageParams,
        cursor_fn: CF,
        resource_fn: RF,
        query_fn: QF,
    ) -> Result<Page<T>, E>
    where
        CF: Fn(&T) -> Uuid,
        CT: Future<Output = Result<T, E>>,
        RF: Fn(Uuid) -> CT,
        RT: Future<Output = Result<Vec<T>, E>>,
        QF: Fn(Option<T>, i64) -> RT,
    {
        let cursor_resource = if let Some(after) = params.after {
            Some(resource_fn(after).await?)
        } else {
            None
        };
        let limit = params.first + 1;
        let mut nodes = query_fn(cursor_resource, limit as i64).await?;

        let has_next_page = if nodes.len() > params.first {
            nodes.remove(nodes.len() - 1);

            true
        } else {
            false
        };

        let end_cursor = nodes.last().map(cursor_fn);

        Ok(Self {
            end_cursor,
            nodes,
            has_next_page,
        })
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PageParams {
    after: Option<Uuid>,
    first: usize,
}

impl Default for PageParams {
    fn default() -> Self {
        Self { after: None, first: 10 }
    }
}

impl PageParams {
    pub fn new(after: Option<Uuid>, first: Option<usize>) -> Self {
        Self {
            after,
            first: first.unwrap_or(10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uuid(value: u128) -> Uuid {
        Uuid::from_u128(value)
    }

    #[tokio::test]
    async fn page_new_sets_has_next_page_and_trims_extra_row() {
        let params = PageParams::new(None, Some(2));

        let page = Page::new(
            &params,
            |node: &Uuid| *node,
            async |_| Ok::<_, sqlx::Error>(Uuid::nil()),
            async |_cursor, limit| {
                assert_eq!(limit, 3);

                Ok::<_, sqlx::Error>(vec![uuid(1), uuid(2), uuid(3)])
            },
        )
        .await
        .unwrap();

        assert_eq!(page.nodes, [uuid(1), uuid(2)]);
        assert_eq!(page.end_cursor, Some(uuid(2)));
        assert!(page.has_next_page);
    }

    #[tokio::test]
    async fn page_new_with_exact_count_returns_no_next_page() {
        let params = PageParams::new(None, Some(2));

        let page = Page::new(
            &params,
            |node: &Uuid| *node,
            async |_| Ok::<_, sqlx::Error>(Uuid::nil()),
            async |_cursor, limit| {
                assert_eq!(limit, 3);

                Ok::<_, sqlx::Error>(vec![uuid(1), uuid(2)])
            },
        )
        .await
        .unwrap();

        assert_eq!(page.nodes, [uuid(1), uuid(2)]);
        assert_eq!(page.end_cursor, Some(uuid(2)));
        assert!(!page.has_next_page);
    }
}
