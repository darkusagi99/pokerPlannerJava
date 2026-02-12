package com.pokerplanner.controllers;

import com.pokerplanner.models.Room;
import com.pokerplanner.services.DataStoreService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.*;

@RestController
@RequestMapping("/api/room")
public class RoomController {

    @Autowired
    private DataStoreService db;

    @GetMapping
    public List<Room> getRooms() {
        return db.getRoomStore();
    }

    @PostMapping
    public ResponseEntity<?> createRoom(@RequestBody String name) {
        final String finalName = name.replace("\"", "");

        synchronized (db.getRoomStore()) {
            if (db.getRoomStore().stream().anyMatch(r -> r.getName().equals(finalName))) {
                return ResponseEntity.status(HttpStatus.CONFLICT).body(Map.of("error", "Room with the same name already exists"));
            }

            Room newRoom = new Room(UUID.randomUUID(), finalName, false, new ArrayList<>());
            db.getRoomStore().add(newRoom);
            return ResponseEntity.status(HttpStatus.CREATED).body(newRoom);
        }
    }

    @GetMapping("/{id}")
    public ResponseEntity<?> getRoom(@PathVariable UUID id) {
        Optional<Room> room = db.getRoomStore().stream()
                .filter(r -> r.getId().equals(id))
                .findFirst();

        if (room.isPresent()) {
            return ResponseEntity.ok(room.get());
        } else {
            return ResponseEntity.status(HttpStatus.NOT_FOUND).body(Map.of("error", "Room not found"));
        }
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<?> deleteRoom(@PathVariable UUID id) {
        synchronized (db.getRoomStore()) {
            boolean removed = db.getRoomStore().removeIf(r -> r.getId().equals(id));
            if (removed) {
                return ResponseEntity.ok(Map.of("deleted", id.toString()));
            } else {
                return ResponseEntity.status(HttpStatus.NOT_FOUND).body(Map.of("error", "Room not found"));
            }
        }
    }
}
