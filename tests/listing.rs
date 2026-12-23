use app::http::codes;
use app::http::envelope::Envelope;
use app::http::listing::{ListQuery, ListRules};
use app::models::User;
use laravel::db::col;
use laravel::pagination::Paginator;
use laravel::prelude::{Json, Query};
use laravel::testing::prelude::*;
use serde_json::Value;

const USERS: ListRules = ListRules {
    search: &["first_name", "email"],
    sort: &["email", "first_name"],
    default_sort: "email",
};

async fn users(Query(list): Query<ListQuery>) -> laravel::Result<Envelope<Vec<User>>> {
    let page = list.paginate(User::query(), &USERS).await?;

    Ok(Envelope::page(codes::M_AUTH_USER, page))
}

/// A page of the web application gets the paginator as it is, for its `Pagination` part.
async fn user_page(Query(list): Query<ListQuery>) -> laravel::Result<Json<Paginator<User>>> {
    Ok(Json(list.paginate(User::query(), &USERS).await?))
}

/// A list of a query that joins a table with columns of the same names, such as `email`.
async fn joined_users(Query(list): Query<ListQuery>) -> laravel::Result<Envelope<Vec<User>>> {
    let users = User::query().left_join("users as other", col("other.id").eq(col("users.id")));
    let page = list.paginate(users, &USERS).await?;

    Ok(Envelope::page(codes::M_AUTH_USER, page))
}

/// The application has no list yet, so these tests add one.
fn with_user_list() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/test/users", users);
                route.get("/test/user-page", user_page);
                route.get("/test/joined-users", joined_users);
            });
        })
        .create()
}

/// One user for each `(first name, email)`.
async fn create_users(users: &[(&'static str, &'static str)]) -> laravel::Result<()> {
    for &(first_name, email) in users {
        User::factory()
            .state(move |user, _| user.first_name(first_name).email(email))
            .create()
            .await?;
    }

    Ok(())
}

async fn list(app: &Application, query: &str) -> Value {
    app.get(format!("/api/test/users?{query}")).await.assert_ok().json()
}

fn emails(body: &Value) -> Vec<&str> {
    let users = body["data"].as_array().unwrap();

    users.iter().map(|user| user["email"].as_str().unwrap()).collect()
}

#[laravel::test(app = with_user_list)]
async fn a_list_has_data_and_meta(app: Application) -> laravel::Result<()> {
    create_users(&[("Ada", "ada@x.test"), ("Bo", "bo@x.test"), ("Cy", "cy@x.test")]).await?;

    let body = list(&app, "per_page=2&page=2").await;

    assert_eq!(body["success"], true);
    assert_eq!(body["message"], "M_AUTH_USER");
    assert_eq!(emails(&body), ["cy@x.test"]);
    assert_eq!(
        body["meta"],
        json!({ "page": 2, "per_page": 2, "total": 3, "last_page": 2 })
    );

    Ok(())
}

#[laravel::test(app = with_user_list)]
async fn a_page_size_above_the_maximum_is_reduced(app: Application) {
    for (query, per_page) in [
        ("", 15),
        ("per_page=100", 100),
        ("per_page=101", 100),
        ("per_page=1000000", 100),
        ("per_page=0", 15),
        ("per_page=-1", 15),
        ("per_page=many", 15),
        ("per_page=", 15),
    ] {
        assert_eq!(list(&app, query).await["meta"]["per_page"], per_page, "{query}");
    }
}

#[laravel::test(app = with_user_list)]
async fn a_search_matches_the_text_as_it_is(app: Application) -> laravel::Result<()> {
    create_users(&[
        ("100% Ada", "ada@x.test"),
        ("Bo_b", "bob@x.test"),
        (r"Cy\", "cy@x.test"),
        ("Dee", "dee@x.test"),
    ])
    .await?;

    for (search, found) in [
        ("%25", vec!["ada@x.test"]),
        ("_", vec!["bob@x.test"]),
        ("%5C", vec!["cy@x.test"]),
        ("DEE", vec!["dee@x.test"]),
        ("@x.test", vec!["ada@x.test", "bob@x.test", "cy@x.test", "dee@x.test"]),
        ("nobody", vec![]),
    ] {
        assert_eq!(
            emails(&list(&app, &format!("search={search}")).await),
            found,
            "{search}"
        );
    }

    Ok(())
}

#[laravel::test(app = with_user_list)]
async fn a_list_sorts_only_by_permitted_columns(app: Application) -> laravel::Result<()> {
    create_users(&[("Cy", "a@x.test"), ("Ada", "b@x.test"), ("Bo", "c@x.test")]).await?;
    let by_email = ["a@x.test", "b@x.test", "c@x.test"];

    for (query, order) in [
        ("", by_email),
        ("sort=first_name", ["b@x.test", "c@x.test", "a@x.test"]),
        ("sort=-first_name", ["a@x.test", "c@x.test", "b@x.test"]),
        ("sort=-email", ["c@x.test", "b@x.test", "a@x.test"]),
        // A column that the list does not permit, and text that is not a column.
        ("sort=-password", by_email),
        ("sort=email%3Bdrop%20table%20users", by_email),
    ] {
        assert_eq!(emails(&list(&app, query).await), order, "{query}");
    }

    Ok(())
}

#[laravel::test(app = with_user_list)]
async fn equal_values_keep_their_order_from_page_to_page(app: Application) -> laravel::Result<()> {
    create_users(&[("Ada", "c@x.test"), ("Ada", "a@x.test"), ("Ada", "b@x.test")]).await?;
    let page = async |page: u8| {
        let body = list(&app, &format!("sort=first_name&per_page=1&page={page}")).await;

        emails(&body)[0].to_owned()
    };

    // The order of creation, which is the order of `id`.
    assert_eq!(
        [page(1).await, page(2).await, page(3).await],
        ["c@x.test", "a@x.test", "b@x.test"]
    );

    Ok(())
}

#[laravel::test(app = with_user_list)]
async fn a_page_link_keeps_the_query_string(app: Application) -> laravel::Result<()> {
    create_users(&[("Ada", "ada@x.test"), ("Bo", "bo@x.test")]).await?;

    let body: Value = app
        .get("/api/test/user-page?per_page=1&search=x.test&sort=-email")
        .await
        .assert_ok()
        .json();
    let next = body["next_page_url"].as_str().unwrap();

    for part in ["per_page=1", "search=x.test", "sort=-email", "page=2"] {
        assert!(next.contains(part), "{next}");
    }

    Ok(())
}

#[laravel::test(app = with_user_list)]
async fn a_list_of_a_joined_query_names_its_own_columns(app: Application) -> laravel::Result<()> {
    create_users(&[("Ada", "b@x.test"), ("Bo", "a@x.test")]).await?;

    let body: Value = app
        .get("/api/test/joined-users?search=x.test&sort=-email")
        .await
        .assert_ok()
        .json();

    assert_eq!(emails(&body), ["b@x.test", "a@x.test"]);

    Ok(())
}
