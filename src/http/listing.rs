//! The rules of each list: `?page=2&per_page=50&search=ada&sort=-created_at`.

use laravel::db::{self, Builder, Condition, Expr, col};
use laravel::model::Model;
use laravel::pagination::Paginator;

pub const DEFAULT_PER_PAGE: u64 = 15;
pub const MAX_PER_PAGE: u64 = 100;
const MAX_SEARCH_LENGTH: usize = 100;

/// The query string of a list. Each field is text, so that a wrong value gives the default and not
/// an error. The paginator reads `page` itself.
#[laravel::query]
pub struct ListQuery {
    pub per_page: Option<String>,
    pub search: Option<String>,
    pub sort: Option<String>,
}

/// What one list permits. The names are columns of the model's table.
pub struct ListRules {
    /// The text columns that `search` looks in.
    pub search: &'static [&'static str],
    /// The columns that `sort` can name. A `-` before the name sorts from high to low.
    pub sort: &'static [&'static str],
    /// The order without a permitted `sort`, such as `-created_at`.
    pub default_sort: &'static str,
}

impl ListQuery {
    /// The page of `query` that the request asks for. Its links keep the query string.
    pub async fn paginate<M: Model>(&self, query: Builder<M>, rules: &ListRules) -> laravel::Result<Paginator<M>> {
        let (column, descending) = self.order(rules);
        let order = |expr: Expr| if descending { expr.desc() } else { expr.asc() };
        let page = query
            .filter(self.matches::<M>(rules.search))
            .order_by(order(own_column::<M>(column)))
            // Rows with the same value must keep their order from one page to the next.
            .order_by(order(M::META.key.expr()))
            .paginate(self.per_page())
            .await?;

        Ok(page.with_query_string())
    }

    fn per_page(&self) -> u64 {
        self.per_page
            .as_deref()
            .and_then(|size| size.parse().ok())
            .filter(|size| *size > 0)
            .unwrap_or(DEFAULT_PER_PAGE)
            .min(MAX_PER_PAGE)
    }

    /// The column to sort on, and whether to sort from high to low.
    fn order(&self, rules: &ListRules) -> (&'static str, bool) {
        fn parts(sort: &str) -> (&str, bool) {
            sort.strip_prefix('-').map_or((sort, false), |column| (column, true))
        }

        self.sort
            .as_deref()
            .map(parts)
            // The permitted name goes into the query, never the text of the request.
            .and_then(|(name, descending)| Some((*rules.sort.iter().find(|column| **column == name)?, descending)))
            .unwrap_or_else(|| parts(rules.default_sort))
    }

    /// Rows where one of the columns contains the search text. `%` and `_` match only themselves.
    fn matches<M: Model>(&self, columns: &[&str]) -> Option<Condition> {
        let text: String = self.search.as_deref()?.chars().take(MAX_SEARCH_LENGTH).collect();

        (!columns.is_empty()).then(|| db::any(columns.iter().map(|column| own_column::<M>(column).contains(&text))))
    }
}

/// The column with the name of its table, so that a joined table cannot make the name ambiguous.
fn own_column<M: Model>(name: &str) -> Expr {
    col(format!("{}.{name}", M::META.table))
}
