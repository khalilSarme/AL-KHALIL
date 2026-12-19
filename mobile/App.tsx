import React from 'react'
import { NavigationContainer, DarkTheme } from '@react-navigation/native'
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs'
import { createNativeStackNavigator } from '@react-navigation/native-stack'
import { StatusBar } from 'expo-status-bar'
import { Text, View } from 'react-native'
import HomeScreen from '@/screens/HomeScreen'
import ProjectsScreen from '@/screens/ProjectsScreen'
import ProjectEditScreen from '@/screens/ProjectEditScreen'
import SiteScreen from '@/screens/SiteScreen'
import TeamScreen from '@/screens/TeamScreen'
import TeamEditScreen from '@/screens/TeamEditScreen'
import ServicesScreen from '@/screens/ServicesScreen'
import ServiceEditScreen from '@/screens/ServiceEditScreen'
import TestimonialsScreen from '@/screens/TestimonialsScreen'
import TestimonialEditScreen from '@/screens/TestimonialEditScreen'
import ProcessScreen from '@/screens/ProcessScreen'
import ProcessEditScreen from '@/screens/ProcessEditScreen'
import SettingsScreen from '@/screens/SettingsScreen'
import { colors } from '@/components/UI'

export type ProjectsStackParamList = {
  ProjectsList: undefined
  ProjectEdit: { index: number } | { create: true }
}
export type TeamStackParamList = {
  TeamList: undefined
  TeamEdit: { index: number } | { create: true }
}
export type ServicesStackParamList = {
  ServicesList: undefined
  ServiceEdit: { index: number } | { create: true }
}
export type TestimonialsStackParamList = {
  TestimonialsList: undefined
  TestimonialEdit: { index: number } | { create: true }
}
export type ProcessStackParamList = {
  ProcessList: undefined
  ProcessEdit: { index: number } | { create: true }
}
export type RootTabParamList = {
  Home: undefined
  Projects: undefined
  Team: undefined
  Services: undefined
  Testimonials: undefined
  Process: undefined
  Site: undefined
  Settings: undefined
}

const Tab = createBottomTabNavigator<RootTabParamList>()
const ProjectsStack = createNativeStackNavigator<ProjectsStackParamList>()
const TeamStackNav = createNativeStackNavigator<TeamStackParamList>()
const ServicesStackNav = createNativeStackNavigator<ServicesStackParamList>()
const TestimonialsStackNav = createNativeStackNavigator<TestimonialsStackParamList>()
const ProcessStackNav = createNativeStackNavigator<ProcessStackParamList>()

const theme = {
  ...DarkTheme,
  colors: {
    ...DarkTheme.colors,
    background: colors.bg,
    card: '#121830',
    border: colors.border,
    primary: colors.brand,
    text: colors.text,
  },
}

function ProjectsStackScreen() {
  return (
    <ProjectsStack.Navigator
      screenOptions={{
        headerStyle: { backgroundColor: '#0d142b' },
        headerTintColor: colors.text,
        headerShadowVisible: false,
        contentStyle: { backgroundColor: colors.bg },
      }}
    >
      <ProjectsStack.Screen name="ProjectsList" component={ProjectsScreen} options={{ title: 'Projects' }} />
      <ProjectsStack.Screen name="ProjectEdit" component={ProjectEditScreen} options={{ title: 'Edit project' }} />
    </ProjectsStack.Navigator>
  )
}

function TeamStackScreen() {
  return (
    <TeamStackNav.Navigator
      screenOptions={{
        headerStyle: { backgroundColor: '#0d142b' },
        headerTintColor: colors.text,
        headerShadowVisible: false,
        contentStyle: { backgroundColor: colors.bg },
      }}
    >
      <TeamStackNav.Screen name="TeamList" component={TeamScreen} options={{ title: 'Team' }} />
      <TeamStackNav.Screen name="TeamEdit" component={TeamEditScreen} options={{ title: 'Edit member' }} />
    </TeamStackNav.Navigator>
  )
}

function ServicesStackScreen() {
  return (
    <ServicesStackNav.Navigator screenOptions={{ headerStyle: { backgroundColor: '#0d142b' }, headerTintColor: colors.text, headerShadowVisible: false, contentStyle: { backgroundColor: colors.bg } }}>
      <ServicesStackNav.Screen name="ServicesList" component={ServicesScreen} options={{ title: 'Services' }} />
      <ServicesStackNav.Screen name="ServiceEdit" component={ServiceEditScreen} options={{ title: 'Edit service' }} />
    </ServicesStackNav.Navigator>
  )
}
function TestimonialsStackScreen() {
  return (
    <TestimonialsStackNav.Navigator screenOptions={{ headerStyle: { backgroundColor: '#0d142b' }, headerTintColor: colors.text, headerShadowVisible: false, contentStyle: { backgroundColor: colors.bg } }}>
      <TestimonialsStackNav.Screen name="TestimonialsList" component={TestimonialsScreen} options={{ title: 'Testimonials' }} />
      <TestimonialsStackNav.Screen name="TestimonialEdit" component={TestimonialEditScreen} options={{ title: 'Edit testimonial' }} />
    </TestimonialsStackNav.Navigator>
  )
}
function ProcessStackScreen() {
  return (
    <ProcessStackNav.Navigator screenOptions={{ headerStyle: { backgroundColor: '#0d142b' }, headerTintColor: colors.text, headerShadowVisible: false, contentStyle: { backgroundColor: colors.bg } }}>
      <ProcessStackNav.Screen name="ProcessList" component={ProcessScreen} options={{ title: 'Process' }} />
      <ProcessStackNav.Screen name="ProcessEdit" component={ProcessEditScreen} options={{ title: 'Edit step' }} />
    </ProcessStackNav.Navigator>
  )
}

function TabIcon({ glyph, color }: { glyph: string; color: string }) {
  return (
    <View
      style={{
        width: 30,
        height: 30,
        borderRadius: 10,
        alignItems: 'center',
        justifyContent: 'center',
        backgroundColor: color === colors.brand ? 'rgba(56,189,248,0.16)' : 'rgba(255,255,255,0.04)',
        borderWidth: 1,
        borderColor: color === colors.brand ? 'rgba(56,189,248,0.28)' : 'rgba(255,255,255,0.08)',
      }}
    >
      <Text style={{ color, fontSize: 14, fontWeight: '800' }}>{glyph}</Text>
    </View>
  )
}

export default function App() {
  return (
    <NavigationContainer theme={theme}>
      <StatusBar style="light" />
      <Tab.Navigator
        screenOptions={{
          headerStyle: { backgroundColor: '#0d142b' },
          headerTintColor: colors.text,
          tabBarStyle: { backgroundColor: '#0d142b', borderTopColor: colors.border, height: 64, paddingBottom: 8, paddingTop: 6 },
          tabBarActiveTintColor: colors.brand,
          tabBarInactiveTintColor: colors.muted,
          tabBarLabelStyle: { fontSize: 10, fontWeight: '600' },
        }}
      >
        <Tab.Screen name="Home" component={HomeScreen} options={{ title: 'Dashboard', tabBarIcon: ({ color }) => <TabIcon glyph="⌂" color={color} /> }} />
        <Tab.Screen name="Projects" component={ProjectsStackScreen} options={{ headerShown: false, tabBarIcon: ({ color }) => <TabIcon glyph="◈" color={color} /> }} />
        <Tab.Screen name="Team" component={TeamStackScreen} options={{ headerShown: false, tabBarIcon: ({ color }) => <TabIcon glyph="☺" color={color} /> }} />
        <Tab.Screen name="Services" component={ServicesStackScreen} options={{ headerShown: false, tabBarIcon: ({ color }) => <TabIcon glyph="✦" color={color} /> }} />
        <Tab.Screen name="Testimonials" component={TestimonialsStackScreen} options={{ headerShown: false, tabBarIcon: ({ color }) => <TabIcon glyph="❝" color={color} /> }} />
        <Tab.Screen name="Process" component={ProcessStackScreen} options={{ headerShown: false, tabBarIcon: ({ color }) => <TabIcon glyph="⇢" color={color} /> }} />
        <Tab.Screen name="Site" component={SiteScreen} options={{ title: 'Site settings', tabBarIcon: ({ color }) => <TabIcon glyph="⚙" color={color} /> }} />
        <Tab.Screen name="Settings" component={SettingsScreen} options={{ tabBarIcon: ({ color }) => <TabIcon glyph="🔑" color={color} /> }} />
      </Tab.Navigator>
    </NavigationContainer>
  )
}
