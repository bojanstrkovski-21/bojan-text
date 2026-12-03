# Pointer events for screenshot runs (--click / --hover) must be in the raw input before the frame starts.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app.rs'
s = rd(p)
s = rep(s, '    pending_events: Vec<egui::Event>,\n', '    pending_events: Vec<egui::Event>,\n    /// pointer events of --click / --hover, handed to egui before the next frame\n    shot_pointer: Vec<egui::Event>,\n')
s = rep(s, '            pending_events: Vec::new(),\n', '            pending_events: Vec::new(),\n            shot_pointer: Vec::new(),\n')
s = rep(s, 'impl eframe::App for App {\n', 'impl eframe::App for App {\n    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {\n        raw_input.events.append(&mut self.shot_pointer);\n    }\n\n')
s = rep(s, '                self.pending_events.push(egui::Event::PointerMoved(*pos));\n                if *click {\n                    for pressed in [true, false] {\n                        self.pending_events.push(',
        '                self.shot_pointer.push(egui::Event::PointerMoved(*pos));\n                if *click {\n                    for pressed in [true, false] {\n                        self.shot_pointer.push(')
wr(p, s)
print('patched16')
