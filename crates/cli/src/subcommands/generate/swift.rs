pub struct Swift;

use super::util::{collect_case, print_auto_generated_file_comment};
use super::code_indenter::CodeIndenter;
use super::Lang;
use spacetimedb_schema::def::{ModuleDef, TableDef, TypeDef, ReducerDef, ScopedTypeName};
use spacetimedb_schema::identifier::Identifier;
use convert_case::{Case, Casing};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::ops::Deref;
// use spacetimedb_lib::sats::AlgebraicTypeRef;
use spacetimedb_schema::type_for_generate::{AlgebraicTypeDef, AlgebraicTypeUse, PrimitiveType};

const INDENT: &str = "    ";

impl Lang for Swift {
    fn table_filename(&self, _module: &ModuleDef, table: &TableDef) -> String {
        let name = collect_case(Case::Pascal, std::iter::once(&table.name));
        format!("{}Table.swift", name)
    }

    fn type_filename(&self, type_name: &ScopedTypeName) -> String {
        let name = collect_case(Case::Pascal, type_name.name_segments());
        format!("{}.swift", name)
    }

    fn reducer_filename(&self, reducer_name: &Identifier) -> String {
        let name = collect_case(Case::Pascal, std::iter::once(reducer_name));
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

    fn generate_type(&self, module: &ModuleDef, typ: &TypeDef) -> String {
        use AlgebraicTypeDef::*;

        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();

        let name = collect_case(Case::Pascal, typ.name.name_segments());

        match &module.typespace_for_generate()[typ.ty] {
            Product(product) => {
                writeln!(out, "public struct {name}: Codable {{").unwrap();
                out.indent(1);
                for (field_ident, field_ty) in &product.elements {
                    let swift_field_name = field_ident.deref().to_case(Case::Camel);
                    let swift_field_type = swift_type(module, field_ty);
                    writeln!(out, "public var {swift_field_name}: {swift_field_type}").unwrap();
                }
                out.dedent(1);
                writeln!(out, "}}").unwrap();
            }
            PlainEnum(plain_enum) => {
                writeln!(out, "public enum {name}: String, Codable {{").unwrap();
                out.indent(1);
                for variant in &plain_enum.variants {
                    let case_name = variant.deref().to_case(Case::Camel);
                    writeln!(out, "case {case_name} = \"{variant}\"").unwrap();
                }
                out.dedent(1);
                writeln!(out, "}}").unwrap();
            }
            Sum(sum) => {
                writeln!(out, "public enum {name}: Codable {{").unwrap();
                out.indent(1);
                for (ident, variant_ty) in &sum.variants {
                    let case_name = ident.deref().to_case(Case::Camel);
                    if matches!(variant_ty, AlgebraicTypeUse::Unit) {
                        writeln!(out, "case {case_name}").unwrap();
                    } else {
                        let swift_variant_type = swift_type(module, variant_ty);
                        writeln!(out, "case {case_name}({swift_variant_type})").unwrap();
                    }
                }
                out.dedent(1);
                writeln!(out, "}}").unwrap();
            }
        }

        out.into_inner()
    }

    fn generate_table(&self, module: &ModuleDef, table: &TableDef) -> String {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        let row_name = collect_case(Case::Pascal, std::iter::once(&table.name)) + "Row";
        let sub_name = collect_case(Case::Pascal, std::iter::once(&table.name)) + "Subscription";
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public struct {row_name}: Codable {{").unwrap();
        out.indent(1);

        let product_def = module.typespace_for_generate()[table.product_type_ref]
            .as_product()
            .expect("table row must be product type");

        for (field_ident, field_ty) in &product_def.elements {
            let swift_field_name = field_ident.deref().to_case(Case::Camel);
            let swift_field_type = swift_type(module, field_ty);
            writeln!(out, "public var {swift_field_name}: {swift_field_type}").unwrap();
        }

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

    fn generate_reducer(&self, module: &ModuleDef, reducer: &ReducerDef) -> String {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        let name = collect_case(Case::Pascal, std::iter::once(&reducer.name));
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public struct {name}ReducerRequest: Codable {{").unwrap();
        out.indent(1);
        for (arg_ident, arg_ty) in &reducer.params_for_generate.elements {
            let swift_arg_name = arg_ident.deref().to_case(Case::Camel);
            let swift_arg_type = swift_type(module, arg_ty);
            writeln!(out, "public var {swift_arg_name}: {swift_arg_type}").unwrap();
        }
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

    fn generate_globals(&self, module: &ModuleDef) -> Vec<(String, String)> {
        let mut out = CodeIndenter::new(String::new(), INDENT);
        print_auto_generated_file_comment(&mut out);
        writeln!(out, "import Foundation").unwrap();
        writeln!(out).unwrap();
        // RemoteTables
        writeln!(out, "public class RemoteTables {{").unwrap();
        out.indent(1);
        for table in super::util::iter_tables(module) {
            let tbl_name_pascal = collect_case(Case::Pascal, std::iter::once(&table.name));
            let handle_type = format!("{}Row", tbl_name_pascal);
            let prop_name = table.name.deref().to_case(Case::Camel);
            writeln!(out, "public var {prop_name}: [{handle_type}] = []").unwrap();
            writeln!(out, "public func subscribeTo{tbl_name_pascal}() -> SubscriptionBuilder {{").unwrap();
            out.indent(1);
            writeln!(out, "return SubscriptionBuilder()").unwrap();
            out.dedent(1);
            writeln!(out, "}}").unwrap();
        }
        out.dedent(1);
        writeln!(out, "}}").unwrap();

        writeln!(out).unwrap();

        // SubscriptionBuilder skeleton
        writeln!(out, "public class SubscriptionBuilder {{").unwrap();
        out.indent(1);
        writeln!(out, "// TODO: build subscription query, filters, etc.").unwrap();
        writeln!(out, "public func whereField(_ field: String, equals value: Any) -> Self {{ return self }}").unwrap();
        writeln!(out, "public func build() {{ /* send subscription */ }}").unwrap();
        out.dedent(1);
        writeln!(out, "}}").unwrap();

        writeln!(out).unwrap();

        // RemoteReducers
        writeln!(out, "public class RemoteReducers {{").unwrap();
        out.indent(1);
        for reducer in super::util::iter_reducers(module) {
            let func_name = reducer.name.deref().to_case(Case::Camel);
            let args_type = collect_case(Case::Pascal, std::iter::once(&reducer.name)) + "ReducerRequest";
            writeln!(out, "public func {func_name}(_ args: {args_type}) {{").unwrap();
            out.indent(1);
            writeln!(out, "// TODO: send reducer request").unwrap();
            out.dedent(1);
            writeln!(out, "}}").unwrap();
        }
        out.dedent(1);
        writeln!(out, "}}").unwrap();

        writeln!(out).unwrap();

        writeln!(out, "public class SpacetimeDBClient {{").unwrap();
        out.indent(1);
        writeln!(out, "public let tables = RemoteTables()").unwrap();
        writeln!(out, "public let reducers = RemoteReducers()").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "public init() {{ }}").unwrap();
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
            _ => "Int".into(),
        },
        AlgebraicTypeUse::String => "String".into(),
        AlgebraicTypeUse::Option(inner) => format!("{}?", swift_type(module, inner)),
        AlgebraicTypeUse::Array(inner) => format!("[{}]", swift_type(module, inner)),
        AlgebraicTypeUse::ScheduleAt => "ScheduleAt".into(),
        AlgebraicTypeUse::Timestamp => "Timestamp".into(),
        AlgebraicTypeUse::TimeDuration => "TimeDuration".into(),
        AlgebraicTypeUse::ConnectionId => "ConnectionId".into(),
        AlgebraicTypeUse::Never => "Never".into(),
        AlgebraicTypeUse::Unit => "Void".into(),
        AlgebraicTypeUse::Ref(r) => {
            let type_def = module.type_def_from_ref(*r).unwrap();
            collect_case(Case::Pascal, type_def.0.name_segments())
        },
        // Fallback for unhandled cases
        _ => "Any".into(),
    }
} 