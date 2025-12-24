const RAM_SIZE: usize = 4096;
const NUM_REGISTERS: usize = 16;
const STACK_SIZE: usize = 16;

struct Chip8 {
    pc: u16, // program counter
    ram: [u8; RAM_SIZE], // 4kb memory
    v_reg: [u8; NUM_REGISTERS], // V0 - VF Registers
    i_reg: u16, // Index Register
    sp: u16, // Stack Pointer
    stack: [u16; STACK_SIZE], // Stack for return addresses
}

impl Chip8 {
    fn new() -> Self{
        Chip8 {
            pc: 0x200, // Programs start at 0x200 (512)
            ram: [0; RAM_SIZE],
            v_reg: [0; NUM_REGISTERS],
            i_reg: 0,
            sp: 0,
            stack: [0; STACK_SIZE],
        }
    }

    fn tick(&mut self) {
        let opcode = self.fetch();
        self.execute(opcode);
    }

    fn fetch(&mut self) -> u16 {
        // read bytes into pc
        let higher_byte = self.ram[self.pc as usize] as u16;
        let lower_byte = self.ram[(self.pc +1) as usize] as u16;

        let opcode = (higher_byte << 8) | lower_byte; // combine (big endian)
        self.pc += 2;
        opcode
    }

    fn execute(&mut self, opcode: u16) {
        println!("Processing Opcode: {:#06x}", opcode);

        let digit1 = (opcode & 0xF000) >> 12;
        let digit2 = (opcode & 0x0F00) >> 8;
        let digit3 = (opcode & 0x00F0) >> 4;
        let digit4 = opcode & 0x000F;

        match (digit1, digit2, digit3, digit4) {
            (0, 0, 0xE, 0) => println!("Action: Clear Screen"),

            // 1NNN: Jump to NNN
            (1, _, _, _) => {
                let nnn = opcode & 0x0FFF; // extract addr
                self.pc = nnn; // jump logic
            },

            (2, _, _, _) = {
                let nnn = opcode & 0x0FFF;
                self.stack[self.sp as usize] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }

            // 6XNN: Set Register VX to NN
            (6, x, _, _) => {
                let nn = (opcode & 0x00FF) as u8;
                self.v_reg[x as usize] = nn;
                println!("Action: Set V{:x} to {:02x}", x, nn);
            }

            // 7XNN: Add NN to Register VX
            (7, x, _, _) => {
                let nn = (opcode & 0x00FF) as u8;
                self.v_reg[x as usize] = self.v_reg[x as usize].wrapping_add(nn);
                println!("Action: Add {:02x} to V{:x}", nn, x);
            }

            _ => println!("Unknown Opcode: {:#04x}", opcode),

        }
    }

}

fn main() {
    let mut cpu = Chip8::new();
    cpu.ram[0x200] = 0x12;
    cpu.ram[0x201] = 0x34;
    cpu.tick();
}
