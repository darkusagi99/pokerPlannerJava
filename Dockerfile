# Multi-stage Dockerfile for Poker Planner (Spring Boot)

# -------- Builder stage --------
FROM maven:3.9.6-eclipse-temurin-17 AS builder

WORKDIR /app

# Copy pom.xml and source code
COPY pom.xml .
COPY src ./src

# Build the application
RUN mvn clean package -DskipTests

# -------- Runtime stage --------
FROM maven:3.9.6-eclipse-temurin-17 AS runtime

WORKDIR /app

# Copy the built JAR from the builder stage
COPY --from=builder /app/target/poker-planner-0.0.1-SNAPSHOT.jar app.jar

EXPOSE 8080

ENTRYPOINT ["java", "-jar", "app.jar"]

