use macroquad::prelude::*;

const WORLD_W: f32 = 1800.0;
const WORLD_H: f32 = 1200.0;

#[derive(Clone)]
struct Person { name: &'static str, x: f32, y: f32, color: Color, lines: [&'static str; 3] }

struct Game {
    x: f32, y: f32, coins: i32, day: u32, energy: i32, reputation: i32,
    wood: i32, herbs: i32, wheat: i32, bread: i32,
    dialogue: Option<(String, String)>, dialogue_step: usize,
    notice: String, notice_timer: f32, quest_done: bool, shop_open: bool,
    facing: Vec2, walk: f32, time: f32,
    menu_open: bool, settings_open: bool, show_controls: bool, fullscreen: bool,
}

impl Game {
    fn new() -> Self {
        Self { x: 900.0, y: 680.0, coins: 12, day: 1, energy: 100, reputation: 0,
            wood: 0, herbs: 0, wheat: 0, bread: 0, dialogue: None, dialogue_step: 0,
            notice: "Добро пожаловать в деревню Тихолесье.".into(), notice_timer: 4.0,
            quest_done: false, shop_open: false, facing: vec2(0.0, 1.0), walk: 0.0, time: 0.0,
            menu_open: true, settings_open: false, show_controls: true, fullscreen: false }
    }
    fn say(&mut self, who: &str, text: &str) { self.dialogue = Some((who.into(), text.into())); }
    fn notify(&mut self, text: &str) { self.notice = text.into(); self.notice_timer = 3.0; }
}

fn window_conf() -> Conf {
    Conf { window_title: "Путь к богатству — средневековая жизнь".into(),
        window_width: 1100, window_height: 720, window_resizable: true, ..Default::default() }
}

fn rect(x:f32,y:f32,w:f32,h:f32,c:Color) { draw_rectangle(x,y,w,h,c); }
fn text(s:&str,x:f32,y:f32,size:f32,c:Color) { draw_text(s,x,y,size,c); }
fn world_text(s:&str,x:f32,y:f32,size:f32,c:Color) { draw_text(s,x,y,size,c); }

fn draw_atlas(texture:&Texture2D,x:f32,y:f32,w:f32,h:f32,sx:f32,sy:f32,sw:f32,sh:f32) {
    draw_texture_ex(texture,x,y,WHITE,DrawTextureParams { dest_size:Some(vec2(w,h)), source:Some(Rect::new(sx,sy,sw,sh)), ..Default::default() });
}

fn ui_button(label: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx,my)=mouse_position();
    let hovered=mx>=x && mx<=x+w && my>=y && my<=y+h;
    draw_rectangle(x,y,w,h,if hovered {Color::new(0.55,0.36,0.19,1.0)} else {Color::new(0.31,0.22,0.16,1.0)});
    draw_rectangle_lines(x,y,w,h,2.0,Color::new(0.82,0.66,0.40,1.0));
    let tw=measure_text(label,None,24,1.0).width;
    text(label,x+(w-tw)/2.0,y+h/2.0+8.0,24.0,Color::new(0.97,0.90,0.73,1.0));
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

#[macroquad::main(window_conf)]
async fn main() {
    // Загружаем системный шрифт Windows с поддержкой кириллицы.
    if let Ok(font) = load_ttf_font("C:/Windows/Fonts/arial.ttf").await {
        set_default_font(font);
    } else if let Ok(font) = load_ttf_font("C:/Windows/Fonts/segoeui.ttf").await {
        set_default_font(font);
    }

    let atlas = load_texture("assets/medievalRTS_spritesheet.png").await.ok();
    if let Some(ref texture) = atlas { texture.set_filter(FilterMode::Nearest); }

    let mut g = Game::new();
    let people = vec![
        Person { name:"Матвей, трактирщик", x:825.0,y:560.0,color:ORANGE,
            lines:["Добро пожаловать в «Старый дуб». Ночлег стоит 5 монет.",
                   "За пять монет здесь можно выспаться и восстановить силы.",
                   "Береги деньги, путник. В этих краях они достаются нелегко."] },
        Person { name:"Агата, торговка", x:1080.0,y:650.0,color:PINK,
            lines:["У меня всегда найдётся работа для честного человека.",
                   "Принеси мне 3 пучка целебных трав — заплачу 9 монет.",
                   "Травы растут на лугах к востоку от деревни."] },
        Person { name:"Борис, лесоруб", x:650.0,y:850.0,color:Color::new(0.55,0.31,0.16,1.0),
            lines:["Дрова нужны всем: кузнецам, пекарям и хозяевам домов.",
                   "Собирай древесину в лесу. За каждую поленницу дадут монету.",
                   "Только не трать силы бездумно. Отдых тоже важен."] },
    ];

    loop {
        let dt = get_frame_time().min(0.05);
        g.time += dt;
        if g.notice_timer > 0.0 { g.notice_timer -= dt; }
        let sw = screen_width(); let sh = screen_height();
        let scale = (sw / 1100.0).min(sh / 720.0).max(0.55);
        let cam_x = (g.x - sw/(2.0*scale)).clamp(0.0, WORLD_W-sw/scale);
        let cam_y = (g.y - sh/(2.0*scale)).clamp(0.0, WORLD_H-sh/scale);
        set_camera(&Camera2D { target: vec2(cam_x+sw/(2.0*scale),cam_y+sh/(2.0*scale)),
            zoom: vec2(2.0*scale/sw, 2.0*scale/sh),
            ..Default::default() });

        // Земля и тропинки
        clear_background(Color::new(0.16,0.25,0.18,1.0));
        rect(0.0,0.0,WORLD_W,WORLD_H,Color::new(0.30,0.43,0.27,1.0));
        // Небольшие пятна травы создают фактуру поля.
        for i in 0..95 { let x=(i as f32*137.0+31.0)%WORLD_W; let y=(i as f32*83.0+17.0)%WORLD_H;
            draw_line(x,y,x+7.0,y-3.0,1.5,Color::new(0.39,0.52,0.31,0.65)); }
        for i in 0..28 { let x=(i as f32*173.0+70.0)%WORLD_W; let y=(i as f32*97.0+40.0)%WORLD_H;
            draw_circle(x,y,2.0,Color::new(0.32,0.48,0.27,1.0)); }
        // Главная дорога
        rect(0.0,650.0,WORLD_W,125.0,Color::new(0.55,0.43,0.29,1.0));
        rect(0.0,700.0,WORLD_W,3.0,Color::new(0.67,0.55,0.38,1.0));
        rect(790.0,400.0,110.0,500.0,Color::new(0.61,0.49,0.34,1.0));
        rect(790.0,400.0,5.0,500.0,Color::new(0.72,0.60,0.43,1.0));
        // Лес на западе и востоке
        for i in 0..24 {
            let x=80.0+(i%6) as f32*85.0; let y=100.0+(i/6) as f32*220.0;
            draw_circle(x+3.0,y+7.0,33.0,Color::new(0.16,0.23,0.14,0.45));
            draw_circle(x,y,31.0,Color::new(0.08,0.22,0.14,1.0));
            draw_circle(x-4.0,y-6.0,23.0,Color::new(0.20,0.42,0.23,1.0));
            draw_circle(x-10.0,y-14.0,6.0,Color::new(0.31,0.53,0.29,0.8));
        }
        for i in 0..18 {
            let x=1300.0+(i%6) as f32*75.0; let y=150.0+(i/6) as f32*230.0;
            draw_circle(x+3.0,y+7.0,32.0,Color::new(0.16,0.23,0.14,0.45));
            draw_circle(x,y,30.0,Color::new(0.08,0.22,0.14,1.0));
            draw_circle(x-4.0,y-6.0,22.0,Color::new(0.20,0.42,0.23,1.0));
            draw_circle(x-10.0,y-14.0,6.0,Color::new(0.31,0.53,0.29,0.8));
        }
        // Дома
        let buildings=[(735.0,470.0,180.0,120.0,"ТРАКТИР"),(1010.0,555.0,160.0,105.0,"ЛАВКА"),
            (520.0,780.0,150.0,110.0,"ЛЕСОПИЛКА"),(1050.0,820.0,190.0,120.0,"ФЕРМА")];
        for (x,y,w,h,label) in buildings {
            rect(x+7.0,y+12.0,w,h,Color::new(0.10,0.12,0.09,0.35));
            rect(x,y,w,h,Color::new(0.48,0.31,0.22,1.0));
            rect(x+5.0,y+5.0,w-10.0,h-10.0,Color::new(0.72,0.49,0.31,1.0));
            rect(x-8.0,y-22.0,w+16.0,34.0,Color::new(0.29,0.14,0.12,1.0));
            rect(x-2.0,y-17.0,w+4.0,5.0,Color::new(0.48,0.25,0.18,1.0));
            rect(x+w*0.42,y+h*0.55,30.0,55.0,Color::new(0.24,0.16,0.11,1.0));
            rect(x+w*0.42+4.0,y+h*0.55+5.0,22.0,20.0,Color::new(0.91,0.69,0.36,1.0));
            world_text(label,x+15.0,y+h+20.0,18.0,Color::new(0.98,0.88,0.66,1.0));
        }
        // Ресурсы для сбора
        for i in 0..9 {
            let x=1200.0+(i%3) as f32*55.0; let y=380.0+(i/3) as f32*60.0;
            draw_circle(x,y,8.0,Color::new(0.28,0.65,0.27,1.0));
            draw_circle(x+5.0,y-4.0,5.0,Color::new(0.49,0.78,0.32,1.0));
        }
        // Персонажи
        for p in &people {
            draw_ellipse(p.x,p.y+8.0,13.0,6.0,0.0,Color::new(0.05,0.08,0.05,0.35));
            draw_circle(p.x,p.y-10.0,10.0,Color::new(0.83,0.65,0.48,1.0));
            rect(p.x-10.0,p.y,20.0,25.0,p.color);
            world_text("!",p.x-3.0,p.y-31.0,22.0,YELLOW);
        }
        // Игрок: простая покадровая покачивающаяся анимация
        let bob=if g.walk>0.0 {(g.time*12.0).sin()*2.0} else {(g.time*2.0).sin()};
        draw_ellipse(g.x,g.y+10.0,14.0,7.0,0.0,Color::new(0.04,0.07,0.04,0.4));
        draw_circle(g.x,g.y-12.0+bob,10.0,Color::new(0.91,0.72,0.55,1.0));
        rect(g.x-11.0,g.y-2.0+bob,22.0,25.0,Color::new(0.25,0.35,0.62,1.0));
        rect(g.x-8.0,g.y+21.0,7.0,10.0,Color::new(0.22,0.14,0.09,1.0));
        rect(g.x+2.0,g.y+21.0,7.0,10.0,DARKBROWN);

        // Настоящие спрайты Kenney Medieval RTS поверх прототипной геометрии.
        if let Some(texture) = &atlas {
            // Бесшовное травяное поле.
            for ty in (0..WORLD_H as i32).step_by(64) {
                for tx in (0..WORLD_W as i32).step_by(64) {
                    draw_atlas(texture,tx as f32,ty as f32,64.0,64.0,128.0,478.0,64.0,64.0);
                }
            }
            // Дороги и перекрёсток.
            for tx in (0..WORLD_W as i32).step_by(64) {
                draw_atlas(texture,tx as f32,650.0,64.0,64.0,64.0,64.0,64.0,64.0);
                draw_atlas(texture,tx as f32,714.0,64.0,64.0,64.0,64.0,64.0,64.0);
            }
            for ty in (400..900).step_by(64) {
                draw_atlas(texture,790.0,ty as f32,64.0,64.0,64.0,0.0,64.0,64.0);
                draw_atlas(texture,854.0,ty as f32,64.0,64.0,64.0,0.0,64.0,64.0);
            }
            draw_atlas(texture,790.0,650.0,64.0,64.0,128.0,64.0,64.0,64.0);
            // Лесные деревья и кустарник.
            for i in 0..24 {
                let x=80.0+(i%6) as f32*85.0; let y=100.0+(i/6) as f32*220.0;
                draw_atlas(texture,x-32.0,y-32.0,64.0,64.0,128.0,239.0,64.0,64.0);
            }
            for i in 0..18 {
                let x=1300.0+(i%6) as f32*75.0; let y=150.0+(i/6) as f32*230.0;
                draw_atlas(texture,x-32.0,y-32.0,64.0,64.0,64.0,320.0,64.0,64.0);
            }
            // Постройки из набора: трактир, лавка, лесопилка и ферма.
            draw_atlas(texture,735.0,440.0,180.0,170.0,384.0,0.0,52.0,48.0);
            draw_atlas(texture,1010.0,525.0,160.0,150.0,320.0,447.0,60.0,60.0);
            draw_atlas(texture,520.0,750.0,150.0,150.0,252.0,512.0,60.0,38.0);
            draw_atlas(texture,1050.0,790.0,190.0,160.0,320.0,383.0,62.0,64.0);
            // NPC и герой — юниты из оригинального набора.
            for (i,p) in people.iter().enumerate() {
                let (sx,sy)=match i { 0=>(496.0,514.0), 1=>(526.0,433.0), _=>(510.0,35.0) };
                draw_atlas(texture,p.x-18.0,p.y-32.0,36.0,48.0,sx,sy,20.0,26.0);
            }
            draw_atlas(texture,g.x-20.0,g.y-34.0,40.0,52.0,533.0,75.0,16.0,24.0);
            // Растения и мелкие элементы на лугу.
            for i in 0..9 {
                let x=1200.0+(i%3) as f32*55.0; let y=380.0+(i/3) as f32*60.0;
                draw_atlas(texture,x-16.0,y-16.0,32.0,32.0,479.0,354.0,32.0,28.0);
            }
        }

        // Движение и взаимодействие
        if g.dialogue.is_none() && !g.shop_open && !g.menu_open {
            let mut d=Vec2::ZERO;
            if is_key_down(KeyCode::W)||is_key_down(KeyCode::Up){d.y-=1.0;}
            if is_key_down(KeyCode::S)||is_key_down(KeyCode::Down){d.y+=1.0;}
            if is_key_down(KeyCode::A)||is_key_down(KeyCode::Left){d.x-=1.0;}
            if is_key_down(KeyCode::D)||is_key_down(KeyCode::Right){d.x+=1.0;}
            g.walk=d.length();
            if d.length()>0.0 && g.energy>0 {
                d=d.normalize();
                g.facing=d;
                let speed=if is_key_down(KeyCode::LeftShift)||is_key_down(KeyCode::RightShift){145.0}else{92.0};
                g.x=(g.x+d.x*speed*dt).clamp(25.0,WORLD_W-25.0);
                g.y=(g.y+d.y*speed*dt).clamp(25.0,WORLD_H-25.0);
                if is_key_down(KeyCode::LeftShift)||is_key_down(KeyCode::RightShift) { g.energy=(g.energy-(dt*2.0) as i32).max(0); }
            }
        }
        if is_key_pressed(KeyCode::E) && g.dialogue.is_none() && !g.shop_open {
            if let Some(p)=people.iter().find(|p| vec2(p.x-g.x,p.y-g.y).length()<85.0) {
                let idx=(g.day as usize-1)%3;
                g.say(p.name,p.lines[idx]);
            } else if (g.x-900.0).abs()<100.0 && (g.y-700.0).abs()<110.0 {
                g.say("Доска объявлений","В деревне есть работа. Поговори с жителями и помоги Агате собрать три пучка трав.");
            } else if g.x>1120.0 && g.x<1450.0 && g.y>300.0 && g.y<570.0 {
                if g.energy>=8 { g.herbs+=1; g.energy-=8; g.notify("Ты собрал целебные травы. (+1)"); }
                else { g.notify("Сил почти не осталось. Отдохни в трактире."); }
            } else if g.x>500.0 && g.x<780.0 && g.y>850.0 && g.y<1030.0 {
                if g.energy>=10 { g.wood+=1; g.energy-=10; g.notify("Ты заготовил древесину. (+1)"); }
                else { g.notify("Слишком устал для работы."); }
            } else { g.notify("Здесь пока нечего делать. Попробуй поговорить с жителями."); }
        }
        if is_key_pressed(KeyCode::Escape) { g.menu_open = !g.menu_open; g.settings_open = false; }
        if is_key_pressed(KeyCode::Space) {
            if g.dialogue.is_some() { g.dialogue=None; }
            else if g.shop_open { g.shop_open=false; }
        }
        if is_key_pressed(KeyCode::B) && g.dialogue.is_none() { g.shop_open=!g.shop_open; }
        if is_key_pressed(KeyCode::N) && g.dialogue.is_none() && !g.shop_open {
            if g.coins>=5 { g.coins-=5; g.day+=1; g.energy=100; g.notify("Ты переночевал в трактире. Наступил новый день."); }
            else { g.notify("Ночлег стоит 5 монет. Пока не хватает денег."); }
        }
        if is_key_pressed(KeyCode::Q) && !g.quest_done {
            if g.herbs>=3 { g.herbs-=3; g.coins+=9; g.reputation+=2; g.quest_done=true; g.notify("Поручение выполнено! +9 монет, +2 репутации."); }
            else { g.notify("Для поручения Агаты нужно собрать 3 пучка трав."); }
        }
        if is_key_pressed(KeyCode::F) {
            if g.wood>0 { g.wood-=1; g.coins+=1; g.notify("Ты продал древесину за 1 монету."); }
            else { g.notify("У тебя нет древесины для продажи."); }
        }

        // Интерфейс
        set_default_camera();
        if g.menu_open {
            draw_rectangle(0.0,0.0,sw,sh,Color::new(0.035,0.045,0.04,0.82));
            let pw=460.0_f32.min(sw-32.0); let ph=if g.settings_open {390.0} else {350.0};
            let px=(sw-pw)/2.0; let py=(sh-ph)/2.0;
            draw_rectangle(px,py,pw,ph,Color::new(0.12,0.13,0.10,0.98));
            draw_rectangle_lines(px,py,pw,ph,3.0,Color::new(0.72,0.54,0.30,1.0));
            let title="ПУТЬ К БОГАТСТВУ"; let tw=measure_text(title,None,34,1.0).width;
            text(title,sw/2.0-tw/2.0,py+58.0,34.0,Color::new(0.96,0.78,0.43,1.0));
            if g.settings_open {
                text("НАСТРОЙКИ",px+35.0,py+112.0,23.0,WHITE);
                text("Масштаб интерфейса: автоматически",px+35.0,py+153.0,18.0,Color::new(0.83,0.82,0.75,1.0));
                text("Управление: WASD / стрелки",px+35.0,py+185.0,18.0,Color::new(0.83,0.82,0.75,1.0));
                if ui_button(if g.fullscreen {"Оконный режим"} else {"Полный экран"},px+70.0,py+220.0,pw-140.0,48.0) { g.fullscreen=!g.fullscreen; set_fullscreen(g.fullscreen); }
                if ui_button("Назад",px+70.0,py+ph-78.0,pw-140.0,48.0) { g.settings_open=false; }
            } else {
                text("Жизнь в средневековой деревне",px+55.0,py+105.0,18.0,Color::new(0.83,0.82,0.75,1.0));
                if ui_button(if g.day==1 && g.coins==12 {"Новая игра"} else {"Продолжить"},px+70.0,py+135.0,pw-140.0,48.0) { g.menu_open=false; }
                if ui_button("Настройки",px+70.0,py+198.0,pw-140.0,48.0) { g.settings_open=true; }
                if ui_button("Управление",px+70.0,py+261.0,pw-140.0,48.0) { g.show_controls=!g.show_controls; }
                if g.show_controls { text("WASD — движение   E — действие   Esc — меню",px+28.0,py+ph-14.0,14.0,Color::new(0.76,0.75,0.68,1.0)); }
            }
            next_frame().await;
            continue;
        }
        rect(12.0,12.0,330.0,116.0,Color::new(0.09,0.12,0.10,0.94));
        rect(12.0,12.0,330.0,3.0,Color::new(0.78,0.61,0.34,1.0));
        text("ПУТЬ К БОГАТСТВУ",25.0,40.0,23.0,Color::new(0.96,0.81,0.52,1.0));
        text(&format!("День {}   Монеты: {}   Репутация: {}",g.day,g.coins,g.reputation),25.0,65.0,18.0,WHITE);
        text(&format!("Энергия: {}%   Дерево: {}   Травы: {}",g.energy,g.wood,g.herbs),25.0,91.0,17.0,WHITE);
        rect(25.0,100.0,180.0,9.0,DARKGRAY);
        rect(25.0,100.0,180.0*g.energy as f32/100.0,9.0,Color::new(0.35,0.72,0.38,1.0));
        rect(12.0,sh-72.0,sw-24.0,60.0,Color::new(0.07,0.08,0.07,0.88));
        text("WASD — движение   E — взаимодействие   Q — сдать поручение   F — продать дрова",25.0,sh-44.0,17.0,WHITE);
        text("N — переночевать (5 монет)   B — лавка   Shift — быстрый шаг   Пробел — закрыть",25.0,sh-20.0,16.0,Color::new(0.85,0.82,0.72,1.0));
        if g.notice_timer>0.0 {
            let w=measure_text(&g.notice,None,20,1.0).width+36.0;
            rect(sw/2.0-w/2.0,135.0,w,38.0,Color::new(0.10,0.12,0.10,0.92));
            text(&g.notice,sw/2.0-w/2.0+18.0,160.0,20.0,WHITE);
        }
        if let Some((who,line))=&g.dialogue {
            rect(40.0,sh-205.0,sw-80.0,112.0,Color::new(0.08,0.07,0.06,0.97));
            rect(40.0,sh-205.0,sw-80.0,4.0,Color::new(0.75,0.57,0.29,1.0));
            text(who,62.0,sh-170.0,23.0,Color::new(0.94,0.77,0.44,1.0));
            text(line,62.0,sh-137.0,20.0,WHITE);
            text("Пробел — продолжить",sw-260.0,sh-112.0,16.0,GRAY);
        }
        if g.shop_open {
            rect(sw/2.0-210.0,sh/2.0-145.0,420.0,290.0,Color::new(0.10,0.09,0.07,0.98));
            text("ЛАВКА ТИХОЛЕСЬЯ",sw/2.0-165.0,sh/2.0-100.0,27.0,Color::new(0.94,0.77,0.44,1.0));
            text("Хлеб — 4 монеты (нажми 1)",sw/2.0-165.0,sh/2.0-45.0,20.0,WHITE);
            text("Семена — 7 монет (нажми 2)",sw/2.0-165.0,sh/2.0-5.0,20.0,WHITE);
            text("Пробел — закрыть лавку",sw/2.0-165.0,sh/2.0+95.0,18.0,GRAY);
            if is_key_pressed(KeyCode::Key1) {
                if g.coins>=4 { g.coins-=4; g.bread+=1; g.notify("Куплен хлеб."); }
                else { g.notify("Не хватает монет."); }
            }
            if is_key_pressed(KeyCode::Key2) {
                if g.coins>=7 { g.coins-=7; g.wheat+=1; g.notify("Куплены семена."); }
                else { g.notify("Не хватает монет."); }
            }
        }
        if g.quest_done {
            text("ПОРУЧЕНИЕ АГАТЫ ВЫПОЛНЕНО",sw-330.0,35.0,17.0,Color::new(0.94,0.82,0.43,1.0));
        }
        next_frame().await;
    }
}
