use crate::components::ChatAvatar;
use dioxus::prelude::*;

#[component]
pub fn ChatsStory() -> Element {
    rsx! {
        div { class: "story",
            ChatAvatar{avatar_url: "https://ocdn.eu/pulscms-transforms/1/we6k9kpTURBXy9mZDE3MmE5NzM1MzdiMjgyOWRiNWIyYTcwNGM3YzdhZi5qcGeSlQPNAQsAzQQqzQJYkwXNBA7NAkjeAAGhMAU"}
            ChatAvatar{avatar_url: "https://ocdn.eu/pulscms-transforms/1/we6k9kpTURBXy9mZDE3MmE5NzM1MzdiMjgyOWRiNWIyYTcwNGM3YzdhZi5qcGeSlQPNAQsAzQQqzQJYkwXNBA7NAkjeAAGhMAU"}
            ChatAvatar{avatar_url: "https://ocdn.eu/pulscms-transforms/1/we6k9kpTURBXy9mZDE3MmE5NzM1MzdiMjgyOWRiNWIyYTcwNGM3YzdhZi5qcGeSlQPNAQsAzQQqzQJYkwXNBA7NAkjeAAGhMAU"}
        }
    }
}
