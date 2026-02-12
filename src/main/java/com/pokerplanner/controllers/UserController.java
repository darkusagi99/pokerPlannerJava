package com.pokerplanner.controllers;

import com.pokerplanner.models.User;
import com.pokerplanner.services.DataStoreService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.UUID;

@RestController
@RequestMapping("/api/users")
public class UserController {

    @Autowired
    private DataStoreService db;

    @PostMapping
    public ResponseEntity<?> createUser(@RequestBody String name) {
        // Rust code expects a JSON string or raw string?
        // In actix-web, web::Json<String> expects a JSON like "name"
        // Let's assume it might be wrapped or just a string. 
        // Based on Rust handlers, name is web::Json<String>.
        
        // Remove quotes if present from JSON string
        final String finalName = name.replace("\"", "");

        synchronized (db.getUserStore()) {
            if (db.getUserStore().stream().anyMatch(u -> u.getName().equals(finalName))) {
                return ResponseEntity.status(HttpStatus.CONFLICT).body(Map.of("error", "User already exists"));
            }

            User newUser = new User(UUID.randomUUID(), finalName);
            db.getUserStore().add(newUser);
            return ResponseEntity.status(HttpStatus.CREATED).body(newUser);
        }
    }

    @GetMapping
    public List<User> getUsers() {
        return db.getUserStore();
    }

    @GetMapping("/{id}")
    public ResponseEntity<?> getUser(@PathVariable UUID id) {
        Optional<User> user = db.getUserStore().stream()
                .filter(u -> u.getId().equals(id))
                .findFirst();
        
        if (user.isPresent()) {
            return ResponseEntity.ok(user.get());
        } else {
            return ResponseEntity.status(HttpStatus.NOT_FOUND).body(Map.of("error", "User not found"));
        }
    }

    @PutMapping("/{id}")
    public ResponseEntity<?> updateUser(@PathVariable UUID id, @RequestBody String newName) {
        final String finalName = newName.replace("\"", "");

        synchronized (db.getUserStore()) {
            if (db.getUserStore().stream().anyMatch(u -> u.getName().equals(finalName))) {
                return ResponseEntity.status(HttpStatus.CONFLICT).body(Map.of("error", "User already exists"));
            }

            Optional<User> userOpt = db.getUserStore().stream()
                    .filter(u -> u.getId().equals(id))
                    .findFirst();

            if (userOpt.isPresent()) {
                userOpt.get().setName(finalName);
                return ResponseEntity.ok(userOpt.get());
            } else {
                return ResponseEntity.status(HttpStatus.NOT_FOUND).body(Map.of("error", "User not found"));
            }
        }
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<?> deleteUser(@PathVariable UUID id) {
        synchronized (db.getUserStore()) {
            boolean removed = db.getUserStore().removeIf(u -> u.getId().equals(id));
            if (removed) {
                return ResponseEntity.ok(Map.of("deleted", id.toString()));
            } else {
                return ResponseEntity.status(HttpStatus.NOT_FOUND).body(Map.of("error", "User not found"));
            }
        }
    }
}
