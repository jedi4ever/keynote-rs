use std::io::Write;
use std::path::Path;

use iwork_core::protobuf::{Message, WireValue};

use crate::Failure;

struct DumpOptions<'a> {
    fields: bool,
    type_id: Option<u32>,
    component: Option<&'a str>,
    path: &'a Path,
}

fn parse_options(args: &[String]) -> Result<DumpOptions<'_>, Failure> {
    let mut options = DumpOptions {
        fields: false,
        type_id: None,
        component: None,
        path: Path::new(""),
    };
    let mut path = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--fields" => options.fields = true,
            "--type" => {
                let value = rest.next().and_then(|v| v.parse().ok());
                options.type_id = Some(value.ok_or_else(|| Failure::Usage("--type needs a number".into()))?);
            }
            "--component" => {
                let value = rest
                    .next()
                    .ok_or_else(|| Failure::Usage("--component needs a name".into()))?;
                options.component = Some(value);
            }
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(file),
            _ => return Err(Failure::Usage("`kn dump` takes one FILE".into())),
        }
    }
    options.path = Path::new(path.ok_or_else(|| Failure::Usage("`kn dump` needs a FILE".into()))?);
    Ok(options)
}

pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let options = parse_options(args)?;
    let deck = crate::open(options.path)?;
    let Some(store) = deck.objects() else {
        return Err(Failure::Runtime(format!(
            "{}: not a Keynote 6+ (IWA) file",
            options.path.display()
        )));
    };
    for object in store.objects() {
        if options.type_id.is_some_and(|t| object.type_id() != Some(t))
            || options.component.is_some_and(|c| object.component != c)
        {
            continue;
        }
        for (index, message) in object.archive.messages.iter().enumerate() {
            writeln!(
                out,
                "#{} type {} in {} ({} bytes) refs {:?}",
                object.identifier(),
                message.type_id,
                object.component,
                message.payload.len(),
                message.object_references
            )?;
            if options.fields {
                if let Some(parsed) = object.message(index) {
                    write_fields(&parsed, 1, out)?;
                }
            }
        }
    }
    Ok(())
}

fn write_fields(message: &Message<'_>, depth: usize, out: &mut dyn Write) -> Result<(), Failure> {
    let indent = "  ".repeat(depth);
    for field in message.fields() {
        match field.value {
            WireValue::Varint(v) => writeln!(out, "{indent}{}: {v}", field.number)?,
            WireValue::Fixed64(v) => writeln!(
                out,
                "{indent}{}: fixed64 {v} ({})",
                field.number,
                f64::from_bits(v)
            )?,
            WireValue::Fixed32(v) => writeln!(
                out,
                "{indent}{}: fixed32 {v} ({})",
                field.number,
                f32::from_bits(v)
            )?,
            WireValue::Bytes(bytes) => write_bytes(field.number, bytes, depth, out)?,
        }
    }
    Ok(())
}

fn write_bytes(number: u32, bytes: &[u8], depth: usize, out: &mut dyn Write) -> Result<(), Failure> {
    let indent = "  ".repeat(depth);
    if let Ok(text) = std::str::from_utf8(bytes) {
        if !text.is_empty() && !text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\t')) {
            return Ok(writeln!(out, "{indent}{number}: {text:?}")?);
        }
    }
    match Message::parse(bytes).filter(|m| !m.fields().is_empty() && depth < 12) {
        Some(nested) => {
            writeln!(out, "{indent}{number} {{")?;
            write_fields(&nested, depth + 1, out)?;
            Ok(writeln!(out, "{indent}}}")?)
        }
        None => Ok(writeln!(
            out,
            "{indent}{number}: bytes {:02x?}",
            &bytes[..bytes.len().min(32)]
        )?),
    }
}
