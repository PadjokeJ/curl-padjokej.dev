use std::io::prelude::*;
use std::str::Split;
use std::{fmt::Display, fs::File};

use reqwest::{self};

use crate::structs::{Projects, Social};

mod structs;

#[macro_use]
extern crate rocket;

const RST: &str = "\x1B[0m";

const BLUE: &str = "\x1B[34m";
// const RED: &str = "\x1B[31m";
const CYAN: &str = "\x1B[36m";

const MAX_LINE_LENGTH: usize = 32;
const WEBSITE_HEADER: &str = "\
\t.----------------.
\t|    PadjokeJ    |
\t'----------------'";

fn shorten<T: Display>(s: T, len: usize) -> String {
    let s = s.to_string();
    let mut short: String = String::new();

    let s = s.split(' ');

    let mut line_length = 0;

    s.for_each(|w| -> () {
        line_length += w.len();

        if line_length > len {
            line_length = w.len();
            short.push_str("\n\t");
        }

        short.push_str(w);
        short.push(' ');
    });

    short
}

fn read_file(filename: &str) -> String {
    let mut file = File::open(filename).unwrap();
    let mut cts = String::new();
    file.read_to_string(&mut cts).unwrap();
    cts
}

fn routes() -> String {
    let s: String = read_file("routes.txt");
    let r: Split<'_, char> = s.split('\n');
    let mut s: String = String::new();

    let p = format!("\t{}${} curl https://padjokej.dev{}", CYAN, BLUE, CYAN);

    r.for_each(|a| -> () {
        if a.len() > 0 {
            s.push_str(&p);
            s.push_str(a);
            s.push_str(RST);
            s.push('\n');
        }
    });

    s
}

#[get("/projects")]
async fn projects() -> String {
    let res = reqwest::get("https://padjokej.dev/projects.json").await;

    return match res {
        Ok(res) => {
            let v: Projects = serde_json::from_str(res.text().await.unwrap().as_str()).unwrap();

            let mut s: String = String::from("/projects:\n\n");

            let mut lines: Vec<String> = Vec::new();
            let mut titles: Vec<String> = Vec::new();

            let mut mt = 0;
            let len = v.projects.len();

            for p in &v.projects {
                let mut l = String::new();

                l.push_str(" => ");
                l.push_str(BLUE);
                l.push_str(p.title.as_str());
                l.push_str(RST);

                titles.push(l.clone());

                mt = if l.len() > mt { l.len() } else { mt };

                l.clear();

                l.push('\t');
                l.push_str(p.description.as_str());

                l.push('\n');

                lines.push(l);
            }

            for i in 0..len {
                s.push_str(format!("{:<width$} : \n", titles[i].as_str(), width = mt).as_str());
                s.push_str(shorten(&lines[i].as_str(), MAX_LINE_LENGTH).as_str());

                s.push('\t');
                s.push_str(BLUE);

                s.push_str(" - ");
                s.push_str(CYAN);
                s.push_str(v.projects[i].u_r_l.as_str());
                s.push_str(RST);

                s.push('\n');
                s.push('\n');
            }

            s
        }
        Err(_) => "/projects:\n\nError rendering page!\n".to_string(),
    };
}

#[get("/socials")]
async fn socials() -> String {
    let route: &str = "/socials:\n\n";

    let res = reqwest::get("https://padjokej.dev/socials.json").await;

    match res {
        Err(_) => shorten(
            route.to_owned() + "Error rendering socials page",
            MAX_LINE_LENGTH,
        ),
        Ok(r) => {
            let body = r.text().await;

            match body {
                Err(_) => shorten(
                    route.to_owned() + "Error rendering socials page",
                    MAX_LINE_LENGTH,
                ),
                Ok(s) => serde_json::from_str::<Vec<Social>>(&s).map_or(
                    shorten(
                        route.to_owned() + "Error serializing socials.json".into(),
                        MAX_LINE_LENGTH,
                    ),
                    |v| {
                        v.iter()
                            .map(|s| {
                                format!("\t=> {BLUE} {}{RST} :\n\t\t{CYAN}{}{RST}", s.name, s.href)
                            })
                            .fold(route.into(), |s, n| format!("{s}{n}\n"))
                    },
                ),
            }
        }
    }
}

#[get("/")]
fn index() -> String {
    let route: &str = "/:";
    let description = shorten(
        "\n\tHello, I'm PadjokeJ, a computer science student from Switzerland.\n",
        MAX_LINE_LENGTH,
    );
    format!(
        "{}\n{}\n{}\n{}\n",
        route,
        WEBSITE_HEADER,
        description,
        routes()
    )
}

#[launch]
fn rocket() -> _ {
    let routes = routes![index, socials, projects];
    let mut file = File::create("routes.txt").unwrap();

    for i in &routes {
        file.write(format!("{}\n", i.uri.path()).as_bytes())
            .unwrap();
    }

    println!("Launching rocket !");
    rocket::build().mount("/", routes)
}
