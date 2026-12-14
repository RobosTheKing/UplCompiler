use std::env;
use std::process::Command;
use dotnetdll::asm;
use dotnetdll::prelude::*;
use dotnetdll::resolved::members;


fn _hello_world() {
    let file_name = "Example.dll";

    // 1. Initialize module
    let module = Module::new("Example.dll");
    let mut res = Resolution::new(module);

    // 2. Define the Assembly metadata explicitly
    let mut assembly = Assembly::new("Example");
    assembly.version = Version::new(1, 0, 0, 0);
    res.assembly = Some(assembly);

    let mut console_assembly_ref = ExternalAssemblyReference::new("System.Console");
    let mut object_assembly_ref = ExternalAssemblyReference::new("System.Private.CoreLib");

    console_assembly_ref.version = Version::new(11, 0, 0, 0);
    object_assembly_ref.version = Version::new(11, 0, 0, 0);

    // 3. Reference mscorlib and System.Console
    let console_assembly = res.push_assembly_reference(console_assembly_ref);
    let object_assembly = res.push_assembly_reference(object_assembly_ref);
    let object = res.push_type_reference(type_ref! { System.Object in #object_assembly });
    let console = res.push_type_reference(type_ref! { System.Console in #console_assembly });

    let console_type: MethodType = BaseType::class(console).into();
    let write_line = res.push_method_reference(
        ExternalMethodReference::new(
            MethodReferenceParent::Type(console_type),
            "WriteLine",
            MethodSignature::static_member(
                ReturnType::VOID,
                vec![
                    Parameter::new(ParameterType::Value(BaseType::String.into()))
                ]
            )
        )
    );



    let mut program_type = TypeDefinition::new(None, "Program");
    program_type.extends = Some(object.into());

    let program_type = res.push_type_definition(program_type);

    // 5. Add the Main method
    let main_method = res.push_method(
        program_type,
        members::Method::new(
            Accessibility::Public,
            msig! { static void () },
            "Main",
            Some(body::Method::new(
                asm! {
                    load_string "Hello, World!";
                    call write_line;
                    Return;
                }
            ))
        )
    );

    // 6. Set the executable entry point
    res.set_entry_point(main_method);

    // 7. Write out the PE executable binary
    let write_opts = WriteOptions {
        is_32_bit: false,
        is_executable: true,
    };

    let bytes = res.write(write_opts).unwrap();
    std::fs::write(file_name, bytes).unwrap();

    println!("Successfully compiled Example.exe!");

    let home = env::var("HOME").unwrap_or_default();
    let dotnet_binary = format!("{}/.dotnet/dotnet", home);

    let output = Command::new(&dotnet_binary)
        .arg(file_name)
        .env("DOTNET_ROOT", format!("{}/.dotnet", home))
        .output()
        .expect("Failed to execute dotnet");

    println!("Output:\n{}", String::from_utf8_lossy(&output.stdout));
    if !output.status.success() {
        eprintln!("Error:\n{}", String::from_utf8_lossy(&output.stderr));
    }
}

trait _VersionExtensions {
    fn new(major: u16, minor: u16, build: u16, revision: u16) -> Version;
}

impl _VersionExtensions for Version {
    fn new(major: u16, minor: u16, build: u16, revision: u16) -> Version {
        Version { major, minor, build, revision }
    }
}