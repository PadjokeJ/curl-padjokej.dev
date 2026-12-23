use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Projects {
    pub projects: Vec<Project>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: String,
    pub image: String,
    pub u_r_l: String,
    pub tech: String,
}

#[derive(Deserialize, Serialize)]
pub struct Social {
    pub name: String,
    pub icon: String,
    pub href: String,
}
