use md_tmpl as runtime;

md_tmpl_macros::include_template!("greeting.tmpl.md" => greeting);
md_tmpl::template!(r#"
---
params: [name = str]
---
Welcome {{ name }}!
"# as Words => inline, crate = crate::runtime);

pub fn template_accessors() -> (&'static md_tmpl::Template, &'static md_tmpl::Template) {
    (greeting::template(), inline::template())
}
