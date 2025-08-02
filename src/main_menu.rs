use std::{f32::consts::PI, time::Instant};

use futures::executor::block_on;
use gamelibrary::{font_loader::FontLoader, get_angle_to_mouse, macroquad_to_rapier, menu::Button, space::{Space, SyncImpulseJointHandle, SyncRigidBodyHandle}, texture_loader::TextureLoader};
use macroquad::{camera::{set_camera, set_default_camera, Camera2D}, color::{Color, BLACK, DARKGRAY}, math::{Rect, Vec2}, miniquad::window::request_quit, text::{draw_text_ex, load_ttf_font, Font, TextParams}, window::clear_background};
use nalgebra::vector;
use rapier2d::prelude::{RevoluteJointBuilder, RigidBodyBuilder};

use crate::{player::body_part::BodyPart, TickContext};

// the main menu can be rendered on top of anything else
pub struct MainMenu {
    font: Font,
    head: BodyPart,
    space: Space,
    head_joint_base: SyncRigidBodyHandle,
    head_joint_base_joint: SyncImpulseJointHandle,
    // new_game_button: Button,
    start_game_button: Button,
    pub start_game: bool
}

impl MainMenu {

    pub async fn new(textures: &mut TextureLoader) -> Self {

        let mut clear_color = Color::default();

        clear_color.a = 0.;


        let start_game_button = Button::new("Start".to_string(), Rect::new(50., 300., 150., 60.), clear_color, Some(clear_color), Some(clear_color), 50, "assets/fonts/CutePixel.ttf".to_string()).await;

        let font = load_ttf_font("assets/fonts/CutePixel.ttf").await.unwrap();
        
        let mut space = Space::new();

        let head_position_macroquad = Vec2 {
            x: 50.,
            y: 200.,
        };

        let head_position_rapier = macroquad_to_rapier(&head_position_macroquad);
        
        let head = BodyPart::new(
            "assets/cat/head.png".to_string(), 
            2, 
            10.,
            Vec2::ZERO, // this position doesnt matter   
            &mut space, 
            textures, 
            String::new(),
            Vec2::new(30., 28.)
        );

        let head_joint_base = space.sync_rigid_body_set.insert_sync(
            RigidBodyBuilder::fixed()
                .position(vector![100., 100.].into())
        );

        let head_joint_base_joint = space.sync_impulse_joint_set.insert_sync(
            space.sync_rigid_body_set.get_local_handle(head_joint_base),
            space.sync_rigid_body_set.get_local_handle(head.body_handle),
            RevoluteJointBuilder::new()
                .local_anchor1(vector![0., 0.].into())
                .local_anchor2(vector![0., -30.].into())
                .limits([-0.4, 0.4])
                .contacts_enabled(false)
            .build(),
            true
        );
        
        Self {
            font,
            space,
            head,
            head_joint_base,
            head_joint_base_joint,
            // new_game_button: new_game_button,
            start_game_button,
            start_game: false,
            
        }
    }

    pub fn angle_head_to_mouse(&mut self, camera_rect: &Rect) {

        let head_joint_handle = self.head_joint_base_joint;

        let head_body = self.space.sync_rigid_body_set.get_sync_mut(self.head.body_handle).unwrap();

        let head_body_pos = Vec2::new(head_body.translation().x, head_body.translation().y);

        let angle_to_mouse = get_angle_to_mouse(head_body_pos, camera_rect);

        head_body.wake_up(true);

        dbg!(angle_to_mouse);

        let head_joint = self.space.sync_impulse_joint_set.get_sync_mut(head_joint_handle).unwrap();

        let target_angle = -angle_to_mouse + (PI / 2.);

        dbg!(target_angle);


        head_joint.data.as_revolute_mut().unwrap().set_motor_position(target_angle, 500., 100.);

        return;

    }
    pub async fn draw(&self, textures: &mut TextureLoader, fonts: &mut FontLoader, camera_rect: &Rect) {

        clear_background(BLACK);
        
        let mut text_params = TextParams::default();

        text_params.font = Some(fonts.get("assets/fonts/FuturaHeavy.ttf").await);
        text_params.color = Color::from_hex(0x990b0f);
        text_params.font_size = 100;

        // airplane mode
        draw_text_ex(
            "LIQUIDATORS",
             50., 
             100., 
             text_params
        );

        let mut camera = Camera2D::from_display_rect(*camera_rect);

        camera.zoom.y = -camera.zoom.y;

        set_camera(
            &camera
        );
        
        self.head.draw(textures, &self.space, false).await;

        set_default_camera();

        self.start_game_button.draw().await;
    
    }

    pub fn tick(&mut self, ctx: &mut TickContext) {
        self.head.tick(&self.space, ctx);

        self.angle_head_to_mouse(ctx.camera_rect);

        self.space.step(&ctx.owned_rigid_bodies, &ctx.owned_colliders, &Vec::new(), ctx.last_tick_duration.as_secs_f32());

        //self.new_game_button.update(Some(ctx.camera_rect));
        self.start_game_button.update(Some(ctx.camera_rect));
        //self.quit_button.update(Some(ctx.camera_rect));
        //self.editor_button.update(Some(ctx.camera_rect));

        // // this is a little dumb
        // if self.new_game_button.clicked {
        //     self.new_game = true;
        // }

        if self.start_game_button.clicked {
            self.start_game = true;
        };

    }
}