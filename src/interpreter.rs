fn comment_handler(source: &str) -> String {

    let mut output:String = String::new();
    let mut block: Vec<&str>;
    let lines: Vec<&str> = source.split("\n").collect();

    for line in lines {
        if line.contains("#") {
            block = line.split("#").collect();
            output += &(String::from(block[0]) + "\n");
        }
        else {
            output += &(String::from(line) + "\n");
        }
    }

    output

}

fn debug_printram(content: &Vec<u8>, target_index: &usize) {
    let mut index = 0;
    while index < content.len() {
        if &index == target_index {
            print!("[{}] ", content[index]);
        } else {
            print!("{} ", content[index]);
        }

        index += 1
    }

    print!("\n");
}

fn debug_printinst(content: &Vec<u8>, target_index: &usize) {
    let mut index = 0;
    let mut item: char;

    while index < content.len() {

        match content[index] {
            0x01=>item='>',
            0x02=>item='<',
            0x03=>item='+',
            0x04=>item='-',
            0x05=>item=',',
            0x06=>item='.',
            0x07=>item='[',
            0x08=>item=']',
            _=>{item='#'}
        }

        if &index == target_index {
            print!("'{}' ", item);
        } else {
            print!("{} ", item);
        }

        index += 1
    }

    print!("\n");
}

fn compilebf(source: &str) -> Vec<u8> {
    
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

pub fn runbf(raw_code: &str, input: &str) {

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
               print!("{}", ram[ptr_ram] as char)
           },
           
           0x06=>{
            if ptr_input < input_buffer.len(){
                ram[ptr_ram] = input_buffer[ptr_input] as u8;
                ptr_input += 1;
            }
            else {
                ram[ptr_ram] = 0;
            }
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

       // debug_printinst(&inst, &ptr_inst);
       // debug_printram(&ram, &ptr_ram);
       // thread::sleep(Duration::from_millis(1000));
       
   }

   println!("{:?}", ram);
   
}