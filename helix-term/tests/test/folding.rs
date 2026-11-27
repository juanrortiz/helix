//! The test documents have no grammar so foldable blocks are computed from
//! indentation: folding `fn a() {` hides `x` and `y` and keeps the closing `}`
//! visible (`fn a() {⋯}`).

use super::*;

// `j`/`k` remember the column they started from; the key sequences that end
// with them also press `;` (collapse selection) to drop it before comparing.

#[tokio::test(flavor = "multi_thread")]
async fn vertical_movement_skips_folds() -> anyhow::Result<()> {
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zaj;",
        "fn a() {\n  x\n  y\n}\n#[z|]#\n",
    ))
    .await?;
    test((
        "fn a() {\n  x\n  y\n}\n#[z|]#\n",
        "ggzaGk;",
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
    ))
    .await?;
    // `za` twice opens the fold again
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zazaj;",
        "fn a() {\n#[ |]# x\n  y\n}\nz\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn horizontal_movement_skips_folds() -> anyhow::Result<()> {
    // `{` -> fold marker -> `}`
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zagll",
        "fn a() {#[\n|]#  x\n  y\n}\nz\n",
    ))
    .await?;
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zaglll",
        "fn a() {\n  x\n  y\n#[}|]#\nz\n",
    ))
    .await?;
    // and back
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zaglllhh",
        "fn a() #[{|]#\n  x\n  y\n}\nz\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn selection_inside_fold_opens_it() -> anyhow::Result<()> {
    // searching for `y` opens the fold: afterwards `j` from the first line no longer skips it
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "za/y<ret>",
        "fn a() {\n  x\n  #[y|]#\n}\nz\n",
    ))
    .await?;
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "za/y<ret>ggj;",
        "fn a() {\n#[ |]# x\n  y\n}\nz\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn fold_selected_lines() -> anyhow::Result<()> {
    // fold the lines of `x` and `y`: `x` stays visible as the header
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "jxxzfggjj;",
        "fn a() {\n  x\n  y\n#[}|]#\nz\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn fold_all_and_unfold_all() -> anyhow::Result<()> {
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zMj;",
        "fn a() {\n  x\n  y\n}\n#[z|]#\n",
    ))
    .await?;
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zMzRj;",
        "fn a() {\n#[ |]# x\n  y\n}\nz\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn folds_follow_edits() -> anyhow::Result<()> {
    // inserting a line above the fold moves the fold with the text
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zaOtop<esc>ggjj;",
        "top\nfn a() {\n  x\n  y\n}\n#[z|]#\n",
    ))
    .await?;
    // undo keeps the fold intact as well
    test((
        "#[f|]#n a() {\n  x\n  y\n}\nz\n",
        "zaOtop<esc>uj;",
        "fn a() {\n  x\n  y\n}\n#[z|]#\n",
    ))
    .await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_c_allman() -> anyhow::Result<()> {
    // brace on its own line, folded from the signature line
    test_with_config(
        AppBuilder::new().with_file("foo.c", None),
        (
            "#[s|]#tatic void f(void)\n{\n    int x;\n}\n\nint y;\n",
            "zaj;",
            "static void f(void)\n{\n    int x;\n}\n#[\n|]#int y;\n",
        ),
    )
    .await?;
    Ok(())
}

/// Folds the block whose header is at the cursor (`za`) and moves down (`j`):
/// the cursor must land on the first line after the folded block.
async fn fold_and_move_down(file: &str, before: &str, after: &str) -> anyhow::Result<()> {
    test_with_config(
        AppBuilder::new().with_file(file, None),
        (before, "zaj;", after),
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_rust() -> anyhow::Result<()> {
    fold_and_move_down(
        "foo.rs",
        "#[f|]#n a() {\n    if x {\n        y();\n    }\n}\n\nfn b() {}\n",
        "fn a() {\n    if x {\n        y();\n    }\n}\n#[\n|]#fn b() {}\n",
    )
    .await?;
    // a method chain spanning several lines is folded as a whole
    fold_and_move_down(
        "foo.rs",
        "fn a() {\n    #[x|]#\n        .b()\n        .c();\n    d();\n}\n",
        "fn a() {\n    x\n        .b()\n        .c();\n    #[d|]#();\n}\n",
    )
    .await?;
    // an inner block
    fold_and_move_down(
        "foo.rs",
        "fn a() {\n    #[i|]#f x {\n        y();\n    }\n    z();\n}\n",
        "fn a() {\n    if x {\n        y();\n    }\n    #[z|]#();\n}\n",
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_cpp() -> anyhow::Result<()> {
    fold_and_move_down(
        "foo.cpp",
        "#[c|]#lass A {\n  public:\n    void m() {\n        x();\n    }\n};\n\nint y;\n",
        "class A {\n  public:\n    void m() {\n        x();\n    }\n};\n#[\n|]#int y;\n",
    )
    .await?;
    // a method inside the class
    fold_and_move_down(
        "foo.cpp",
        "class A {\n    #[v|]#oid m() {\n        x();\n    }\n    int z;\n};\n",
        "class A {\n    void m() {\n        x();\n    }\n    #[i|]#nt z;\n};\n",
    )
    .await?;
    fold_and_move_down(
        "foo.cpp",
        "#[n|]#amespace ns {\nint x;\n}\n\nint y;\n",
        "namespace ns {\nint x;\n}\n#[\n|]#int y;\n",
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_c() -> anyhow::Result<()> {
    fold_and_move_down(
        "foo.c",
        "#[i|]#nt main(void) {\n    for (;;) {\n        x();\n    }\n}\n\nint y;\n",
        "int main(void) {\n    for (;;) {\n        x();\n    }\n}\n#[\n|]#int y;\n",
    )
    .await?;
    fold_and_move_down(
        "foo.c",
        "#[s|]#truct s {\n    int a;\n    int b;\n};\n\nint y;\n",
        "struct s {\n    int a;\n    int b;\n};\n#[\n|]#int y;\n",
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_python() -> anyhow::Result<()> {
    // no closing delimiter: the fold ends with the last line of the block
    fold_and_move_down(
        "foo.py",
        "#[d|]#ef f():\n    x = 1\n    return x\n\ny = 2\n",
        "def f():\n    x = 1\n    return x\n#[\n|]#y = 2\n",
    )
    .await?;
    // a method inside a class
    fold_and_move_down(
        "foo.py",
        "class A:\n    #[d|]#ef m(self):\n        pass\n\n    def n(self):\n        pass\n",
        "class A:\n    def m(self):\n        pass\n#[\n|]#    def n(self):\n        pass\n",
    )
    .await?;
    // the first statement of a function body
    fold_and_move_down(
        "foo.py",
        "def f():\n    #[i|]#f x:\n        a()\n    return 1\n",
        "def f():\n    if x:\n        a()\n    #[r|]#eturn 1\n",
    )
    .await?;
    // a whole class
    fold_and_move_down(
        "foo.py",
        "#[c|]#lass A:\n    def m(self):\n        pass\n\n    def n(self):\n        pass\nx = 1\n",
        "class A:\n    def m(self):\n        pass\n\n    def n(self):\n        pass\n#[x|]# = 1\n",
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_block_comments() -> anyhow::Result<()> {
    // comments are injected into the `comment` grammar: the multi-line
    // comment node is only found in the layer of the host language
    fold_and_move_down(
        "foo.c",
        "#[/|]#*\n * a\n * b\n */\nint x;\n",
        "/*\n * a\n * b\n */\n#[i|]#nt x;\n",
    )
    .await?;
    // inside a function body
    fold_and_move_down(
        "foo.c",
        "int f(void) {\n    #[/|]#*\n     * a\n     */\n    return 0;\n}\n",
        "int f(void) {\n    /*\n     * a\n     */\n    #[r|]#eturn 0;\n}\n",
    )
    .await?;
    // text after `/*` on the first line
    fold_and_move_down(
        "foo.c",
        "#[/|]#* a\n   b */\nint x;\n",
        "/* a\n   b */\n#[i|]#nt x;\n",
    )
    .await?;
    fold_and_move_down(
        "foo.cpp",
        "#[/|]#*\n * a\n */\nclass A {};\n",
        "/*\n * a\n */\n#[c|]#lass A {};\n",
    )
    .await?;
    fold_and_move_down(
        "foo.rs",
        "#[/|]#*\n * a\n */\nfn b() {}\n",
        "/*\n * a\n */\n#[f|]#n b() {}\n",
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn syntax_fold_block_comment_display() -> anyhow::Result<()> {
    // the closing `*/` stays visible after the fold marker (`/*⋯*/`):
    // `gl` -> `*` of `/*`, `l` -> fold marker, `l` -> `*/`
    test_with_config(
        AppBuilder::new().with_file("foo.c", None),
        (
            "#[/|]#*\n * a\n */\nint x;\n",
            "zaglll",
            "/*\n * a\n #[*|]#/\nint x;\n",
        ),
    )
    .await
}
