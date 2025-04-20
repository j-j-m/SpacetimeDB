pub struct Swift;

use super::util::{collect_case, print_auto_generated_file_comment};
use super::code_indenter::CodeIndenter;
use super::Lang;
use spacetimedb_schema::def::{ModuleDef, TableDef, TypeDef, ReducerDef, ScopedTypeName};
use spacetimedb_schema::identifier::Identifier;
use convert_case::{Case, Casing};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::fmt::Write;
// use spacetimedb_lib::sats::AlgebraicTypeRef;
use spacetimedb_schema::type_for_generate::{AlgebraicTypeDef, AlgebraicTypeUse, PrimitiveType};

const INDENT: &str = "    ";

impl Lang for Swift {
    fn table_filename(&self, _module: &ModuleDef, table: &TableDef) -> String {
        let name = collect_case(Case::Pascal, table.name.name_segments());
        format!("{}Table.swift", name)
    }

    fn type_filename(&self, type_name: &ScopedTypeName) -> String {
        let name = collect_case(Case::Pascal, type_name.name_segments());
        format!("{}.swift", name)
    }

    fn reducer_filename(&self, reducer_name: &Identifier) -> String {
        let name = collect_case(Case::Pascal, reducer_name.name_segments());
        format!("{}Reducer.swift", name)
    }

    fn format_files(&self, generated_files: BTreeSet<PathBuf>) -> anyhow::Result<()> {
        // Try `swift-format` then fallback to `swiftformat` if available.
        let try_run = |cmd_name: &str| -> anyhow::Result<()> {
            let output = std::process::Command::new(cmd_name)
                .arg("--version")
                .output();
            if output.is_err() {
                // tool not available
                return Err(anyhow::anyhow!("tool not found"));
            }
            let mut cmd = std::process::Command::new(cmd_name);
            // For swift-format: `swift-format -i FILES...`
            if cmd_name == "swift-format" {
                cmd.arg("-i");
            }
            for path in &generated_files {
                cmd.arg(path);
            }
            let status = cmd.status()?;
            if !status.success() {
                eprintln!("Warning: {cmd_name} exited with status {:?}", status);
            }
            Ok(())
        };
        if try_run("swift-format").is_err() {
            let _ = try_run("swiftformat");
        }
        Ok(())
    }

    fn generate_type(&self, _module: &ModuleDef, typ: &TypeDef) -> String {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        let name = collect_case(Case::Pascal, typ.name.name_segments());
        // Placeholder implementation – mirror SATS definitions in future.
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "// TODO: Replace placeholder with actual generated Swift type").unwrap();
        writeln!(out, "public struct {name}: Codable {{}}").unwrap();
        out.into_inner()
    }

    fn generate_table(&self, _module: &ModuleDef, table: &TableDef) -> String {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        let row_name = collect_case(Case::Pascal, table.name.name_segments()) + "Row";
        let sub_name = collect_case(Case::Pascal, table.name.name_segments()) + "Subscription";
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public struct {row_name}: Codable {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: Add fields").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public class {sub_name} {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: Implement subscription handling").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();
        out.into_inner()
    }

    fn generate_reducer(&self, _module: &ModuleDef, reducer: &ReducerDef) -> String {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        let name = collect_case(Case::Pascal, reducer.name.name_segments());
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public struct {name}ReducerRequest: Codable {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: Add reducer arguments").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public struct {name}ReducerResponse: Codable {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: Add response fields").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();
        out.into_inner()
    }

    fn generate_globals(&self, _module: &ModuleDef) -> Vec<(String, String)> {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public class SpacetimeDBClient {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: Placeholder websocket wrapper").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();
        vec![("SpacetimeDBClient.swift".to_string(), out.into_inner())]
    }

    fn clap_value() -> clap::builder::PossibleValue {
        clap::builder::PossibleValue::new("swift").aliases(["swift5", "swiftui"])
    }
}

fn swift_type(module: &ModuleDef, ty: &AlgebraicTypeUse) -> String {
    match ty {
        AlgebraicTypeUse::Primitive(p) => match p {
            PrimitiveType::Bool => "Bool".into(),
            PrimitiveType::I8 => "Int8".into(),
            PrimitiveType::U8 => "UInt8".into(),
            PrimitiveType::I32 => "Int32".into(),
            PrimitiveType::U32 => "UInt32".into(),
            PrimitiveType::I64 => "Int64".into(),
            PrimitiveType::U64 => "UInt64".into(),
            PrimitiveType::F32 => "Float".into(),
            PrimitiveType::F64 => "Double".into(),
        },
        AlgebraicTypeUse::String => "String".into(),
        AlgebraicTypeUse::Option(inner) => format!("{}?", swift_type(module, inner)),
        AlgebraicTypeUse::Vec(inner) => format!("[{}]", swift_type(module, inner)),
        AlgebraicTypeUse::HashMap(k, v) => format!("[{}: {}]", swift_type(module, k), swift_type(module, v)),
        AlgebraicTypeUse::Identity => "Identity".into(),
        AlgebraicTypeUse::ConnectionId => "ConnectionId".into(),
        AlgebraicTypeUse::Never => "Never".into(),
        AlgebraicTypeUse::Unit => "Void".into(),
        AlgebraicTypeUse::Ref(r) => collect_case(Case::Pascal, module.type_def_from_ref(*r).unwrap().0.name_segments()),
    }
} 