fn comment_handler(source: &str) -> String {
    /* Add comment support for # similar to python 
        Also removes empty line*/

    let mut output:String = String::new();
    let mut block: Vec<&str>;
    let mut newline: String;
    let lines: Vec<&str> = source.split("\n").collect();

    for current_line in lines {

        // generate newline based on currentline
        if current_line.contains("#") {
            block = current_line.split("#").collect();
            newline = String::from(block[0]);
        } else {
            newline = String::from(current_line);
        }

        // add newline if it is not empty
        for character in newline.chars() {
            if !['\t', ' '].contains(&character) {
                output += &newline;
                break;
            }
        }      

    }

    output
}

fn compilebf(source: &str) -> Vec<u8> {
    /* Converts source code into a u8 array of commands */

    let mut output: Vec<u8> = Vec::new();

    for item in source.chars() {

        match item {
            '>'=>output.push(0x01),
            '<'=>output.push(0x02),
            '+'=>output.push(0x03),
            '-'=>output.push(0x04),
            ','=>output.push(0x05),
            '.'=>output.push(0x06),
            '['=>output.push(0x07),
            ']'=>output.push(0x08),
            _=>{}
        }

    }

    output

}

pub fn mainloop(raw_code: &str, input: &str) -> Vec<u8> {
    /* run brainfuck code */

    let source = comment_handler(raw_code);
    let input_buffer: Vec<char> = input.chars().collect();

    let inst = compilebf(&source);
    let mut ram: Vec<u8> = vec![0x00];
    let mut ptr_ram: usize = 0;
    let mut ptr_inst: usize = 0;
    let mut ptr_input: usize = 0;
    let mut brac_counter: i64;

    while ptr_inst < inst.len() {

        match inst[ptr_inst] {

            0x01=>{
                ptr_ram += 1;
                if ptr_ram > ram.len() - 1 {
                    ram.push(0x00)
                }
            },
            0x02=>{
                if ptr_ram > 0 {
                    ptr_ram -= 1;
                } else {
                    ram.insert(0, 0x00);
                }
            },
            0x03=>{
                if ram[ptr_ram] == 255 {
                    ram[ptr_ram] = 0;
                } else {
                    ram[ptr_ram] += 1;
                }
            },
            0x04=>{
                if ram[ptr_ram] == 0 {
                    ram[ptr_ram] = 255;
                } else {
                    ram[ptr_ram] -= 1;
                }
            },
            0x05=>{
                if ptr_input < input_buffer.len(){
                    ram[ptr_ram] = input_buffer[ptr_input] as u8;
                    ptr_input += 1;
                }
                else {
                    ram[ptr_ram] = 0;
                }
            },
            0x06=>{
                print!("{}", ram[ptr_ram] as char)
            },
            0x07=>{
                if ram[ptr_ram] == 0 {
                    brac_counter = 1;
                    while inst[ptr_inst] != 0x08 || brac_counter != 0 {

                        ptr_inst += 1;
                        if inst[ptr_inst] == 0x08 {
                            brac_counter -= 1;
                        } else if inst[ptr_inst] == 0x07 {
                            brac_counter += 1;
                        }
                    }
                }
            },
            0x08=>{
                if ram[ptr_ram] != 0 {
                    brac_counter = -1;
                    while inst[ptr_inst] != 0x07 || brac_counter != 0 {
                        ptr_inst -= 1;
                        if inst[ptr_inst] == 0x08 {
                            brac_counter -= 1;
                        } else if inst[ptr_inst] == 0x07 {
                            brac_counter += 1;
                        }
                    }

                    ptr_inst -= 1;
                }

            }

            _=>{}
        }

        ptr_inst += 1;


    }

    ram

}

#[cfg(test)]
mod tests {
    use crate::interpreter::{self, comment_handler, compilebf};

    struct BFTest {
        code: String,
        input: String,
        result: Vec<u8>,
    }

    #[test]
    fn test_commenthandler() {

        let source = "#!/usr/bin/rustfuck\n> >>#comment\n\n  \n\t\n";
        let result_expected = "> >>";
        let result_actual = comment_handler(source);

        assert_eq!(result_actual, result_expected);

    }

    #[test]
    fn test_compilebf() {

        let source = "a><+cv-,1.[]";
        let result_expected: Vec<u8> = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        let result_actual = compilebf(source);

        assert_eq!(result_actual, result_expected);

    }

    #[test]
    fn test_mainloop() {

        let testcode = vec![

            BFTest{
                code: String::from("+>->[+]>+++[->+<]>>++[>+<[-]]>>,>+[+]>,"),
                input: String::from("!"),
                result: vec![0x01, 0xff, 0x00, 0x00, 0x03, 0x00, 0x01, 0x21, 0x00, 0x00],
            },

        ];
        let mut result: Vec<u8>;

        for test in testcode {
            
            result = interpreter::mainloop(&test.code, &test.input);
            assert_eq!(result, test.result);

        }

    }

}